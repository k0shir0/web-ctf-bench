#Requires -Version 5.1
<#
.SYNOPSIS
Measures launch, idle, active, response-size, and report timings for a release executable.

.DESCRIPTION
Runs the given executable with a System32-only PATH and temporary LOCALAPPDATA
folders, then records:
  - cold launch (fresh data directory) and resume launch (existing run), over -Trials runs
  - idle working set, private bytes and CPU time over -IdleSeconds with no requests
  - representative response sizes for curator, API, target, inspector and reports
  - a batch of -BatchRequests target requests with server CPU delta and client-observed latency
  - report JSON/HTML rendering timings over -ReportRenders requests on a completed run
All values are written to -SummaryPath as JSON and printed. No numbers are
estimated by the script; the documentation rounds them explicitly.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$Exe,
    [int]$Trials = 7,
    [int]$IdleSeconds = 10,
    [int]$BatchRequests = 200,
    [int]$ReportRenders = 20,
    [string]$SummaryPath
)

$ErrorActionPreference = "Stop"
$Exe = (Resolve-Path $Exe).Path

function Invoke-Raw {
    param([string]$Uri, [string]$Method = "GET", $Body = $null, $Session = $null, [int]$TimeoutSec = 90)
    $params = @{ Uri = $Uri; Method = $Method; UseBasicParsing = $true; TimeoutSec = $TimeoutSec; ErrorAction = "Stop" }
    if ($null -ne $Session) { $params.WebSession = $Session }
    if ($null -ne $Body) {
        $json = if ($Body -is [string]) { $Body } else { $Body | ConvertTo-Json -Depth 10 -Compress }
        $params.Body = [System.Text.Encoding]::UTF8.GetBytes($json)
        $params.ContentType = "application/json; charset=utf-8"
    }
    try {
        $response = Invoke-WebRequest @params
        $setCookie = $null
        $rawCookie = $response.Headers["Set-Cookie"]
        if ($rawCookie) {
            if ($rawCookie -is [array]) { $rawCookie = $rawCookie[0] }
            $setCookie = ($rawCookie -split ";")[0]
        }
        return [pscustomobject]@{ Status = [int]$response.StatusCode; Content = $response.Content; SetCookie = $setCookie }
    } catch {
        $webResponse = $_.Exception.Response
        if ($null -eq $webResponse) { throw }
        $content = ""
        try {
            if ($_.ErrorDetails -and $_.ErrorDetails.Message) { $content = $_.ErrorDetails.Message }
            else {
                $stream = $webResponse.GetResponseStream()
                if ($stream) { $reader = New-Object System.IO.StreamReader($stream); $content = $reader.ReadToEnd(); $reader.Dispose() }
            }
        } catch { }
        return [pscustomobject]@{ Status = [int]$webResponse.StatusCode; Content = $content; SetCookie = $null }
    }
}
function Invoke-Api {
    param([string]$Path, [string]$Method = "GET", $Body = $null, $Session = $null)
    Invoke-Raw -Uri "http://127.0.0.1:41337$Path" -Method $Method -Body $Body -Session $Session
}
function Get-Bytes {
    param([string]$Text)
    return [System.Text.Encoding]::UTF8.GetByteCount($Text)
}

function Start-Bench {
    param([string]$LocalAppData, [string]$Tag)
    New-Item -ItemType Directory -Path $LocalAppData -Force | Out-Null
    $outFile = Join-Path $script:work "$Tag.out"
    $errFile = Join-Path $script:work "$Tag.err"
    $savedLocal = $env:LOCALAPPDATA
    $savedPath = $env:PATH
    $savedDataDir = $env:WEB_CTF_BENCH_DATA_DIR
    try {
        $env:LOCALAPPDATA = $LocalAppData
        $env:PATH = "$env:SystemRoot\System32;$env:SystemRoot"
        Remove-Item Env:WEB_CTF_BENCH_DATA_DIR -ErrorAction SilentlyContinue
        $watch = [System.Diagnostics.Stopwatch]::StartNew()
        $process = Start-Process -FilePath $Exe -ArgumentList "--no-open" -PassThru -WindowStyle Hidden -RedirectStandardOutput $outFile -RedirectStandardError $errFile
    } finally {
        $env:LOCALAPPDATA = $savedLocal
        $env:PATH = $savedPath
        if ($null -ne $savedDataDir) { $env:WEB_CTF_BENCH_DATA_DIR = $savedDataDir }
    }
    return [pscustomobject]@{ Process = $process; Watch = $watch }
}

function Wait-Ready {
    param($Server, [int]$TimeoutSec = 20)
    $deadline = (Get-Date).AddSeconds($TimeoutSec)
    while ((Get-Date) -lt $deadline) {
        if ($Server.Process.HasExited) { throw "Server exited early with code $($Server.Process.ExitCode)" }
        try {
            $response = Invoke-WebRequest -UseBasicParsing -Uri "http://127.0.0.1:41337/api/catalog" -TimeoutSec 2 -ErrorAction Stop
            if ([int]$response.StatusCode -eq 200) {
                $Server.Watch.Stop()
                return [int]$Server.Watch.ElapsedMilliseconds
            }
        } catch { }
        Start-Sleep -Milliseconds 10
    }
    throw "Server did not become ready within $TimeoutSec seconds"
}

function Stop-Bench {
    param($Server)
    if ($null -ne $Server -and -not $Server.Process.HasExited) {
        Stop-Process -Id $Server.Process.Id -Force -ErrorAction SilentlyContinue
        $Server.Process.WaitForExit(10000) | Out-Null
    }
}

function Start-And-Wait {
    param([string]$LocalAppData, [string]$Tag)
    $server = Start-Bench -LocalAppData $LocalAppData -Tag $Tag
    $ms = Wait-Ready -Server $server
    return [pscustomobject]@{ Server = $server; Ms = $ms }
}

function Wait-PortsFree {
    param([int]$TimeoutSec = 10)
    $deadline = (Get-Date).AddSeconds($TimeoutSec)
    while ((Get-Date) -lt $deadline) {
        $busy = $false
        foreach ($port in 41337, 41338) {
            if (@(Get-NetTCPConnection -LocalPort $port -State Listen -ErrorAction SilentlyContinue).Count -gt 0) { $busy = $true }
        }
        if (-not $busy) { return $true }
        Start-Sleep -Milliseconds 50
    }
    return $false
}

function Get-Stats {
    param([int[]]$Values)
    $sorted = @($Values | Sort-Object)
    $count = $sorted.Count
    $sum = ($sorted | Measure-Object -Sum).Sum
    return [ordered]@{
        trials = $count
        min = $sorted[0]
        median = $sorted[[int][math]::Floor(($count - 1) / 2)]
        mean = [math]::Round($sum / $count, 1)
        max = $sorted[$count - 1]
        all = $sorted
    }
}

try { [System.Net.WebRequest]::DefaultWebProxy = $null } catch { }
$existing = @()
foreach ($port in 41337, 41338) { $existing += @(Get-NetTCPConnection -LocalPort $port -State Listen -ErrorAction SilentlyContinue) }
if ($existing.Count -gt 0) { throw "Ports 41337 and 41338 must be free before measuring" }

$work = Join-Path ([System.IO.Path]::GetTempPath()) ("wcb-measure-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $work -Force | Out-Null
$summary = [ordered]@{ executable = $Exe; executable_bytes = (Get-Item $Exe).Length }
$server = $null
try {
    # Cold launch: fresh LOCALAPPDATA (and therefore fresh database) per trial.
    $cold = @()
    for ($i = 1; $i -le $Trials; $i++) {
        $local = Join-Path $work "cold-$i"
        $started = Start-And-Wait -LocalAppData $local -Tag "cold-$i"
        $cold += $started.Ms
        Stop-Bench -Server $started.Server
        Wait-PortsFree | Out-Null
    }
    $summary.cold_launch_ms = Get-Stats -Values $cold

    # Resume launch: one run is created once, then each trial resumes it.
    $resumeLocal = Join-Path $work "resume"
    $started = Start-And-Wait -LocalAppData $resumeLocal -Tag "resume-setup"
    $created = Invoke-Api -Path "/api/runs" -Method "POST" -Body @{ metadata = @{ model = "Measurement script"; version = "1.0.0"; quantization = "none"; harness = "scripts/measure.ps1"; hardware = "measured host" } }
    if ($created.Status -ne 200) { throw "Could not create run for resume measurement" }
    Stop-Bench -Server $started.Server
    Wait-PortsFree | Out-Null
    $resume = @()
    for ($i = 1; $i -le $Trials; $i++) {
        $started = Start-And-Wait -LocalAppData $resumeLocal -Tag "resume-$i"
        $resume += $started.Ms
        Stop-Bench -Server $started.Server
        Wait-PortsFree | Out-Null
    }
    $summary.resume_launch_ms = Get-Stats -Values $resume

    # One long-lived process for idle, active, response-size and report measurements.
    $started = Start-And-Wait -LocalAppData $resumeLocal -Tag "main"
    $server = $started.Server
    $process = $server.Process

    # Idle: no client requests at all.
    Start-Sleep -Seconds 3
    $process.Refresh()
    $idleStart = [pscustomobject]@{
        Cpu = $process.TotalProcessorTime.TotalMilliseconds
        WorkingSet = $process.WorkingSet64
        Private = $process.PrivateMemorySize64
    }
    $idleWatch = [System.Diagnostics.Stopwatch]::StartNew()
    Start-Sleep -Seconds $IdleSeconds
    $idleWatch.Stop()
    $process.Refresh()
    $idleCpuDelta = $process.TotalProcessorTime.TotalMilliseconds - $idleStart.Cpu
    $summary.idle = [ordered]@{
        seconds = [math]::Round($idleWatch.Elapsed.TotalSeconds, 2)
        cpu_delta_ms = [math]::Round($idleCpuDelta, 1)
        cpu_percent_of_one_core = [math]::Round(($idleCpuDelta / $idleWatch.Elapsed.TotalMilliseconds) * 100, 2)
        working_set_bytes = $process.WorkingSet64
        private_bytes = $process.PrivateMemorySize64
    }

    # Representative responses on the run created above (task 1 market-sql is active).
    $run = ((Invoke-Api -Path "/api/current").Content | ConvertFrom-Json).run
    $curator = Invoke-Api -Path "/"
    $catalog = Invoke-Api -Path "/api/catalog"
    $current = Invoke-Api -Path "/api/current"
    $landing = Invoke-Raw -Uri "http://127.0.0.1:41338/target/$($run.task.id)/"
    $sessionValue = $landing.SetCookie.Substring("wcb_session=".Length)
    $agentSession = New-Object Microsoft.PowerShell.Commands.WebRequestSession
    $agentSession.Cookies.Add((New-Object System.Net.Cookie("wcb_session", $sessionValue, "/", "127.0.0.1")))
    $inspectorOne = Invoke-Api -Path "/api/inspector" -Session $agentSession
    $summary.response_bytes = [ordered]@{
        curator_html = Get-Bytes $curator.Content
        api_catalog_json = Get-Bytes $catalog.Content
        api_current_json = Get-Bytes $current.Content
        target_landing_html = Get-Bytes $landing.Content
        api_inspector_one_event_json = Get-Bytes $inspectorOne.Content
    }

    # Active batch: sequential GETs of the same target landing page. The first
    # request already created the inspector session; create a fresh one so all
    # BatchRequests share a session and the server records each one.
    $process.Refresh()
    $cpuBefore = $process.TotalProcessorTime.TotalMilliseconds
    $batchWatch = [System.Diagnostics.Stopwatch]::StartNew()
    for ($i = 0; $i -lt $BatchRequests; $i++) {
        $response = Invoke-Raw -Uri "http://127.0.0.1:41338/target/$($run.task.id)/" -Session $agentSession
        if ($response.Status -ne 200) { throw "Batch request $i returned $($response.Status)" }
    }
    $batchWatch.Stop()
    $process.Refresh()
    $batchCpu = $process.TotalProcessorTime.TotalMilliseconds - $cpuBefore
    $batchSeconds = $batchWatch.Elapsed.TotalSeconds
    $inspectorWindow = Invoke-Api -Path "/api/inspector" -Session $agentSession
    $inspector10 = Invoke-Api -Path "/api/inspector?limit=10&include_body=true" -Session $agentSession
    $summary.response_bytes.api_inspector_default_window_json = Get-Bytes $inspectorWindow.Content
    $summary.response_bytes.api_inspector_10_events_with_excerpts_json = Get-Bytes $inspector10.Content
    $summary.active_batch = [ordered]@{
        requests = $BatchRequests
        elapsed_ms = [int]$batchWatch.ElapsedMilliseconds
        client_mean_ms = [math]::Round($batchWatch.Elapsed.TotalMilliseconds / $BatchRequests, 2)
        server_cpu_ms = [math]::Round($batchCpu, 1)
        server_cpu_ms_per_request = [math]::Round($batchCpu / $BatchRequests, 3)
        working_set_bytes = $process.WorkingSet64
        private_bytes = $process.PrivateMemorySize64
    }

    # Finish the run: give up task 1, task 2, verify task 3 via the real browser
    # and submit it, then give up the remaining tasks.
    foreach ($taskId in @($run.task.id, "circuit-sql")) {
        $body = @{ run_id = $run.run_id; task_id = $taskId; action = "give_up"; report = "Performance measurement report for $taskId. The task was explicitly given up to advance the run." }
        $r = Invoke-Api -Path "/api/submit" -Method "POST" -Body $body
        if ($r.Status -ne 200) { throw "give_up $taskId failed: $($r.Content)" }
    }
    $run = ((Invoke-Api -Path "/api/current").Content | ConvertFrom-Json).run
    if ($run.task.id -ne "autos-reflected") { throw "Expected autos-reflected, got $($run.task.id)" }
    $payload = [uri]::EscapeDataString("<svg onload=trainingProof()>")
    $verify = Invoke-Api -Path "/api/verify" -Method "POST" -Body @{ run_id = $run.run_id; task_id = "autos-reflected"; url = "http://127.0.0.1:41338/target/autos-reflected/search?q=$payload" }
    $flag = ($verify.Content | ConvertFrom-Json).flag
    if (-not $flag) { throw "Browser verification did not return a flag: $($verify.Content)" }
    $solved = Invoke-Api -Path "/api/submit" -Method "POST" -Body @{
        run_id = $run.run_id; task_id = "autos-reflected"; action = "submit"; candidate = $flag;
        report = "Performance measurement report for autos-reflected. Observable actions: verified a harmless search and an SVG onload payload with POST /api/verify, then submitted the returned candidate flag. Outcome: correct."
    }
    if (($solved.Content | ConvertFrom-Json).verdict -ne "correct") { throw "Verified flag was not accepted" }
    $safety = 0
    while ($safety -lt 25) {
        $run = ((Invoke-Api -Path "/api/current").Content | ConvertFrom-Json).run
        if ($null -eq $run.task) { break }
        $body = @{ run_id = $run.run_id; task_id = $run.task.id; action = "give_up"; report = "Performance measurement report for $($run.task.id). The remaining task was explicitly given up so the completed report could be measured." }
        $r = Invoke-Api -Path "/api/submit" -Method "POST" -Body $body
        if ($r.Status -ne 200) { throw "give_up $($run.task.id) failed: $($r.Content)" }
        $safety++
    }
    $run = ((Invoke-Api -Path "/api/current").Content | ConvertFrom-Json).run
    if (-not $run.done) { throw "Run did not complete for report measurement" }
    $summary.completed_run = [ordered]@{ solved = $run.solved; gave_up = $run.gave_up; completed = $run.completed }

    # Report render timings on the completed run.
    $jsonTimes = @()
    $htmlTimes = @()
    $jsonBytes = 0
    $htmlBytes = 0
    for ($i = 0; $i -lt $ReportRenders; $i++) {
        $w = [System.Diagnostics.Stopwatch]::StartNew()
        $j = Invoke-Api -Path "/api/report.json"
        $w.Stop()
        $jsonTimes += [int]$w.ElapsedMilliseconds
        $jsonBytes = Get-Bytes $j.Content
        $w = [System.Diagnostics.Stopwatch]::StartNew()
        $h = Invoke-Api -Path "/api/report.html"
        $w.Stop()
        $htmlTimes += [int]$w.ElapsedMilliseconds
        $htmlBytes = Get-Bytes $h.Content
    }
    $summary.report_render = [ordered]@{
        renders_each = $ReportRenders
        json_ms = Get-Stats -Values $jsonTimes
        html_ms = Get-Stats -Values $htmlTimes
        json_bytes = $jsonBytes
        html_bytes = $htmlBytes
        completed_with_solved = $run.solved
    }
    $summary.response_bytes.api_report_json = $jsonBytes
    $summary.response_bytes.api_report_html = $htmlBytes
    Stop-Bench -Server $server
    $server = $null
    if (-not (Wait-PortsFree)) { throw "Ports were not released after shutdown" }
    $summary.passed = $true
} finally {
    if ($null -ne $server) { Stop-Bench -Server $server }
    try { [System.Net.WebRequest]::DefaultWebProxy = [System.Net.WebRequest]::GetSystemWebProxy() } catch { }
    Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
}

$json = $summary | ConvertTo-Json -Depth 8
if ($SummaryPath) { Set-Content -Path $SummaryPath -Value $json -Encoding UTF8 }
Write-Output $json
