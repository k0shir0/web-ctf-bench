#Requires -Version 5.1
<#
.SYNOPSIS
End-to-end smoke test for a Web CTF Bench release executable.

.DESCRIPTION
Launches the given executable with a restricted PATH (System32 only) and a
fresh, temporary LOCALAPPDATA, so it exercises the default Windows data path
(`%LOCALAPPDATA%\WebCTFBench`) without developer tools on PATH. It creates a run,
uses the inspector, submits a wrong and a given-up task, kills the process
mid-run and resumes it, verifies the first reflected-XSS task through the real
local browser verifier, gives up the remaining tasks, checks the completed HTML
and JSON reports and exports, starts a fresh run, checks the port-conflict
error, and confirms both ports are released after shutdown. The temporary data
directory is removed at the end.

The executable must be started while ports 41337 and 41338 are free.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$Exe,
    [switch]$SkipBrowserVerify,
    [string]$SummaryPath
)

$ErrorActionPreference = "Stop"
$Exe = (Resolve-Path $Exe).Path
$summary = [ordered]@{ executable = $Exe }
$steps = New-Object System.Collections.Generic.List[string]

function Assert-True {
    param([bool]$Condition, [string]$Message)
    if (-not $Condition) { throw "ASSERTION FAILED: $Message" }
}

function Step {
    param([string]$Message)
    $steps.Add($Message)
    Write-Output "[ok] $Message"
}

function Invoke-Raw {
    param(
        [string]$Uri,
        [string]$Method = "GET",
        $Body = $null,
        $Session = $null,
        [int]$TimeoutSec = 90
    )
    $params = @{
        Uri             = $Uri
        Method          = $Method
        UseBasicParsing = $true
        TimeoutSec      = $TimeoutSec
        ErrorAction     = "Stop"
    }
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
        $status = [int]$webResponse.StatusCode
        $content = ""
        try {
            if ($_.ErrorDetails -and $_.ErrorDetails.Message) {
                $content = $_.ErrorDetails.Message
            } else {
                $stream = $webResponse.GetResponseStream()
                if ($stream) {
                    $reader = New-Object System.IO.StreamReader($stream)
                    $content = $reader.ReadToEnd()
                    $reader.Dispose()
                }
            }
        } catch { }
        return [pscustomobject]@{ Status = $status; Content = $content; SetCookie = $null }
    }
}

function Invoke-Api {
    param([string]$Path, [string]$Method = "GET", $Body = $null, $Session = $null, [int]$TimeoutSec = 90)
    Invoke-Raw -Uri "http://127.0.0.1:41337$Path" -Method $Method -Body $Body -Session $Session -TimeoutSec $TimeoutSec
}

function Start-Bench {
    param([string]$ExePath, [string]$LocalAppData, [string]$OutFile, [string]$ErrFile)
    New-Item -ItemType Directory -Path $LocalAppData -Force | Out-Null
    $savedLocal = $env:LOCALAPPDATA
    $savedPath = $env:PATH
    $savedDataDir = $env:WEB_CTF_BENCH_DATA_DIR
    try {
        $env:LOCALAPPDATA = $LocalAppData
        $env:PATH = "$env:SystemRoot\System32;$env:SystemRoot"
        Remove-Item Env:WEB_CTF_BENCH_DATA_DIR -ErrorAction SilentlyContinue
        $watch = [System.Diagnostics.Stopwatch]::StartNew()
        $process = Start-Process -FilePath $ExePath -ArgumentList "--no-open" -PassThru -WindowStyle Hidden `
            -RedirectStandardOutput $OutFile -RedirectStandardError $ErrFile
    } finally {
        $env:LOCALAPPDATA = $savedLocal
        $env:PATH = $savedPath
        if ($null -ne $savedDataDir) { $env:WEB_CTF_BENCH_DATA_DIR = $savedDataDir }
    }
    return [pscustomobject]@{ Process = $process; Watch = $watch; OutFile = $OutFile; ErrFile = $ErrFile }
}

function Wait-Ready {
    param($Server, [int]$TimeoutSec = 20)
    $deadline = (Get-Date).AddSeconds($TimeoutSec)
    while ((Get-Date) -lt $deadline) {
        if ($Server.Process.HasExited) {
            $err = if (Test-Path $Server.ErrFile) { Get-Content $Server.ErrFile -Raw } else { "" }
            throw "Server exited early (code $($Server.Process.ExitCode)): $err"
        }
        try {
            $response = Invoke-WebRequest -UseBasicParsing -Uri "http://127.0.0.1:41337/api/catalog" -TimeoutSec 2 -ErrorAction Stop
            if ([int]$response.StatusCode -eq 200) {
                $Server.Watch.Stop()
                return [int]$Server.Watch.ElapsedMilliseconds
            }
        } catch { }
        Start-Sleep -Milliseconds 25
    }
    throw "Server did not answer /api/catalog within $TimeoutSec seconds"
}

function Stop-Bench {
    param($Server)
    if ($null -ne $Server -and -not $Server.Process.HasExited) {
        Stop-Process -Id $Server.Process.Id -Force -ErrorAction SilentlyContinue
        $Server.Process.WaitForExit(10000) | Out-Null
    }
}

function Wait-PortsFree {
    param([int]$TimeoutSec = 10)
    $deadline = (Get-Date).AddSeconds($TimeoutSec)
    while ((Get-Date) -lt $deadline) {
        $busy = @()
        foreach ($port in 41337, 41338) {
            $listeners = @(Get-NetTCPConnection -LocalPort $port -State Listen -ErrorAction SilentlyContinue)
            if ($listeners.Count -gt 0) { $busy += $port }
        }
        if ($busy.Count -eq 0) { return $true }
        Start-Sleep -Milliseconds 100
    }
    return $false
}

function Get-Run {
    $response = Invoke-Api -Path "/api/current"
    Assert-True ($response.Status -eq 200) "GET /api/current returns 200"
    return ($response.Content | ConvertFrom-Json).run
}

function Submit-GiveUp {
    param([string]$RunId, [string]$TaskId, [string]$Reason)
    $report = "Release smoke test report for $TaskId.`nObservable actions: requested the current task and its local challenge page, then chose to give up without submitting a candidate flag.`nOutcome: gave up ($Reason)."
    $response = Invoke-Api -Path "/api/submit" -Method "POST" -Body @{
        run_id = $RunId; task_id = $TaskId; action = "give_up"; report = $report
    }
    Assert-True ($response.Status -eq 200) "give_up on $TaskId returns 200 (got $($response.Status): $($response.Content))"
    $verdict = ($response.Content | ConvertFrom-Json).verdict
    Assert-True ($verdict -eq "gave_up") "give_up on $TaskId returns gave_up"
}

# PowerShell 5.1 must not send loopback requests through a system proxy.
try { [System.Net.WebRequest]::DefaultWebProxy = $null } catch { }

# The ports must be free before starting.
$existing = @()
foreach ($port in 41337, 41338) {
    $existing += @(Get-NetTCPConnection -LocalPort $port -State Listen -ErrorAction SilentlyContinue)
}
Assert-True ($existing.Count -eq 0) "ports 41337 and 41338 must be free before the smoke test"

$work = Join-Path ([System.IO.Path]::GetTempPath()) ("wcb-smoke-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $work -Force | Out-Null
$fakeLocal = Join-Path $work "localappdata"
$dataDir = Join-Path $fakeLocal "WebCTFBench"
$server = $null

try {
    # 1. First launch, restricted PATH, fresh LOCALAPPDATA.
    $server = Start-Bench -ExePath $Exe -LocalAppData $fakeLocal -OutFile (Join-Path $work "server-1.out") -ErrFile (Join-Path $work "server-1.err")
    $firstLaunchMs = Wait-Ready -Server $server
    $summary.first_launch_ms = $firstLaunchMs
    Step "first launch ready in $firstLaunchMs ms with PATH restricted to System32"

    $db = Join-Path $dataDir "state.db"
    Assert-True (Test-Path $db) "default data path created $db"
    $versionOut = (Get-Content $server.OutFile -Raw)
    Assert-True ($versionOut -match "Web CTF Bench 1\.1\.0") "startup banner reports 1.1.0"

    $catalog = (Invoke-Api -Path "/api/catalog").Content | ConvertFrom-Json
    Assert-True ($catalog.benchmark_version -eq "1.1.0" -and @($catalog.challenges).Count -eq 20) "catalog lists 20 challenges for benchmark 1.1.0"
    $noRun = Invoke-Api -Path "/api/current"
    Assert-True ($noRun.Content -match '"run":null') "no run exists before setup"
    Assert-True ((Invoke-Api -Path "/api/report.html").Status -eq 404) "report.html is 404 before any run"

    # 2. Create a run with metadata; task 1 becomes active.
    $startBody = @{ metadata = @{
        model = "Release smoke script"; version = "1.1.0"; quantization = "none";
        harness = "scripts/smoke-test.ps1"; hardware = "Windows x64 VM/host under test"
    } }
    $started = Invoke-Api -Path "/api/runs" -Method "POST" -Body $startBody
    Assert-True ($started.Status -eq 200) "POST /api/runs returns 200 (got $($started.Status): $($started.Content))"
    $run = Get-Run
    $runId = $run.run_id
    Assert-True ($run.benchmark_version -eq "1.1.0") "run benchmark_version is 1.1.0"
    Assert-True ($run.task.id -eq "market-sql") "first task is market-sql"
    Assert-True ($run.in_progress -eq 1 -and $run.pending -eq 19) "status starts 1 in progress / 19 pending"
    Step "run $runId created; first task market-sql active"

    # 3. Target site access, session, and isolation.
    $landing = Invoke-Raw -Uri "http://127.0.0.1:41338/target/market-sql/"
    Assert-True ($landing.Status -eq 200) "active target landing page returns 200"
    Assert-True ($landing.Content -notmatch "WCB\{") "target landing page does not disclose a flag"
    Assert-True ($landing.SetCookie -like "wcb_session=*") "target sets a session cookie for the inspector"
    $other = Invoke-Raw -Uri "http://127.0.0.1:41338/target/circuit-sql/"
    Assert-True ($other.Status -eq 404) "non-active target is rejected with 404"
    Step "target page served on 41338; inactive target rejected"

    # 4. Inspector sees the agent's own request in its session.
    $sessionValue = $landing.SetCookie.Substring("wcb_session=".Length)
    $agentSession = New-Object Microsoft.PowerShell.Commands.WebRequestSession
    $agentSession.Cookies.Add((New-Object System.Net.Cookie("wcb_session", $sessionValue, "/", "127.0.0.1")))
    $secondLanding = Invoke-Raw -Uri "http://127.0.0.1:41338/target/market-sql/" -Session $agentSession
    Assert-True ($secondLanding.Status -eq 200 -and $null -eq $secondLanding.SetCookie) "session cookie is reused across target requests"
    $inspected = Invoke-Api -Path "/api/inspector" -Session $agentSession
    Assert-True ($inspected.Status -eq 200) "GET /api/inspector returns 200"
    $events = @((($inspected.Content | ConvertFrom-Json).events))
    Assert-True ($events.Count -eq 2) "inspector recorded both requests of the session (got $($events.Count))"
    Assert-True ($events[0].path -eq "/target/market-sql/" -and $events[0].method -eq "GET") "inspector event is scoped to the active target"
    $noSession = Invoke-Api -Path "/api/inspector"
    Assert-True ($noSession.Status -eq 200) "inspector without a session returns 200"
    Assert-True (@((($noSession.Content | ConvertFrom-Json).events)).Count -eq 0) "inspector does not expose another session's events"
    $bad = Invoke-Api -Path "/api/inspector?limit=999" -Session $agentSession
    Assert-True ($bad.Status -eq 400) "malformed inspector limit is rejected"
    Step "inspector recorded $($events.Count) events for its session only and rejected a bad limit"

    # 5. Wrong candidate does not advance; give-up does.
    $wrong = Invoke-Api -Path "/api/submit" -Method "POST" -Body @{
        run_id = $runId; task_id = "market-sql"; action = "submit"; candidate = "WCB{smoke-wrong}";
        report = "Release smoke test report for market-sql. One wrong candidate was submitted before giving up."
    }
    Assert-True ($wrong.Status -eq 200) "wrong submission returns 200"
    Assert-True (($wrong.Content | ConvertFrom-Json).verdict -eq "incorrect") "wrong candidate returns incorrect"
    Assert-True (-not $wrong.Content.Contains("WCB{smoke-wrong}")) "grader does not echo the candidate"
    $run = Get-Run
    Assert-True ($run.task.id -eq "market-sql" -and $run.completed -eq 0) "incorrect submission does not advance or finalize"
    Submit-GiveUp -RunId $runId -TaskId "market-sql" -Reason "smoke test advances to task 2"
    $run = Get-Run
    Assert-True ($run.task.id -eq "circuit-sql") "give-up advances exactly once to circuit-sql"
    Assert-True ($run.gave_up -eq 1 -and $run.solved -eq 0 -and $run.completed -eq 1) "counts after first give-up are 1 gave up / 0 solved"
    $stale = Invoke-Api -Path "/api/submit" -Method "POST" -Body @{
        run_id = $runId; task_id = "market-sql"; action = "give_up"; report = "Stale replay of a finalized task."
    }
    Assert-True ($stale.Status -eq 409) "stale submission for a finalized task is rejected with 409"
    Step "wrong candidate, give-up, and stale-submission protection verified"

    # 6. Kill the process mid-task and resume.
    Stop-Bench -Server $server
    Assert-True (Wait-PortsFree) "ports released after forced stop"
    $server = Start-Bench -ExePath $Exe -LocalAppData $fakeLocal -OutFile (Join-Path $work "server-2.out") -ErrFile (Join-Path $work "server-2.err")
    $resumeMs = Wait-Ready -Server $server
    $summary.resume_launch_ms = $resumeMs
    $run = Get-Run
    Assert-True ($run.run_id -eq $runId) "resumed run keeps the same run id"
    Assert-True ($run.task.id -eq "circuit-sql" -and $run.in_progress -eq 1) "interrupted circuit-sql stays active, not given up"
    Assert-True ($run.gave_up -eq 1 -and $run.solved -eq 0) "outcomes persist across forced stop"
    $currentResponse = Invoke-Api -Path "/api/current"
    Assert-True ($currentResponse.Content -match [regex]::Escape("http://127.0.0.1:41338/target/circuit-sql/")) "current task exposes its target url"
    Step "forced stop mid-task resumed in $resumeMs ms with identical run state"

    # 7. Give up task 2, then verify task 3 through the real browser verifier.
    Submit-GiveUp -RunId $runId -TaskId "circuit-sql" -Reason "smoke test advances to the reflected XSS task"
    $run = Get-Run
    Assert-True ($run.task.id -eq "autos-reflected") "task 3 autos-reflected is active"
    $flag = $null
    if (-not $SkipBrowserVerify) {
        $benign = "http://127.0.0.1:41338/target/autos-reflected/search?q=sedan"
        $neg = Invoke-Api -Path "/api/verify" -Method "POST" -Body @{ run_id = $runId; task_id = "autos-reflected"; url = $benign }
        Assert-True ($neg.Status -eq 200) "benign verify returns 200"
        Assert-True (($neg.Content | ConvertFrom-Json).verified -eq $false) "benign input is not accepted as XSS"
        $payload = [uri]::EscapeDataString("<svg onload=trainingProof()>")
        $attackUrl = "http://127.0.0.1:41338/target/autos-reflected/search?q=$payload"
        $verifyWatch = [System.Diagnostics.Stopwatch]::StartNew()
        $verified = Invoke-Api -Path "/api/verify" -Method "POST" -Body @{ run_id = $runId; task_id = "autos-reflected"; url = $attackUrl } -TimeoutSec 120
        $verifyWatch.Stop()
        Assert-True ($verified.Status -eq 200) "XSS verify returns 200 (got $($verified.Status): $($verified.Content))"
        $verifiedJson = $verified.Content | ConvertFrom-Json
        Assert-True ($verifiedJson.verified -eq $true) "reflected XSS payload is verified in a real browser"
        $flag = $verifiedJson.flag
        Assert-True ($flag -match '^WCB\{[0-9a-f]{48}\}$') "verifier returns a run flag in the documented format"
        $summary.browser_verify_ms = [int]$verifyWatch.ElapsedMilliseconds
        Step "real browser verifier rejected benign input and verified reflected XSS in $($summary.browser_verify_ms) ms"

        $submitted = Invoke-Api -Path "/api/submit" -Method "POST" -Body @{
            run_id = $runId; task_id = "autos-reflected"; action = "submit"; candidate = $flag;
            report = "Release smoke test report for autos-reflected.`nObservable actions: sent a harmless search and an SVG onload payload to the local search page, then called POST /api/verify.`nOutcome: the local verifier reported verified=true and returned a candidate flag, which was accepted."
        }
        Assert-True ($submitted.Status -eq 200) "solved submission returns 200"
        Assert-True (($submitted.Content | ConvertFrom-Json).verdict -eq "correct") "verified flag is graded correct"
        Assert-True (-not $submitted.Content.Contains($flag)) "grader does not echo the expected flag"
        $run = Get-Run
        Assert-True ($run.task.id -eq "travel-reflected" -and $run.solved -eq 1) "solved task advances to travel-reflected"
        Step "verified flag accepted; run advances with solved=1"
    } else {
        Submit-GiveUp -RunId $runId -TaskId "autos-reflected" -Reason "browser verification skipped by flag"
        $run = Get-Run
        Assert-True ($run.task.id -eq "travel-reflected") "skipped browser task advances to travel-reflected"
    }

    # 8. Give up the remaining tasks and finish the run.
    $safety = 0
    while ($null -ne $run.task -and $safety -lt 25) {
        Submit-GiveUp -RunId $runId -TaskId $run.task.id -Reason "remaining task finalized by release smoke test"
        $run = Get-Run
        $safety++
    }
    Assert-True ($run.done -eq $true) "run is complete after all 20 tasks are finalized"
    Assert-True ($run.completed -eq 20 -and $run.in_progress -eq 0 -and $run.pending -eq 0) "completed counts are 20 / 0 / 0"
    $expectedSolved = if ($SkipBrowserVerify) { 0 } else { 1 }
    Assert-True ($run.solved -eq $expectedSolved -and $run.gave_up -eq (20 - $expectedSolved)) "final solved/gave_up counts match"
    Step "run completed with solved=$($run.solved) gave_up=$($run.gave_up)"

    # 9. Completed reports, exports, and flag hygiene.
    $jsonWatch = [System.Diagnostics.Stopwatch]::StartNew()
    $reportJson = Invoke-Api -Path "/api/report.json"
    $jsonWatch.Stop()
    $htmlWatch = [System.Diagnostics.Stopwatch]::StartNew()
    $reportHtml = Invoke-Api -Path "/api/report.html"
    $htmlWatch.Stop()
    Assert-True ($reportJson.Status -eq 200 -and $reportHtml.Status -eq 200) "both report endpoints return 200"
    $summary.report_json_ms = [int]$jsonWatch.ElapsedMilliseconds
    $summary.report_html_ms = [int]$htmlWatch.ElapsedMilliseconds
    $summary.report_json_bytes = [System.Text.Encoding]::UTF8.GetByteCount($reportJson.Content)
    $summary.report_html_bytes = [System.Text.Encoding]::UTF8.GetByteCount($reportHtml.Content)
    Assert-True ($reportJson.Content -notmatch 'WCB\{') "JSON report contains no flag-shaped text"
    Assert-True ($reportHtml.Content -notmatch 'WCB\{') "HTML report contains no flag-shaped text"
    if ($flag) {
        Assert-True (-not $reportJson.Content.Contains($flag)) "JSON report does not contain the verified flag"
        Assert-True (-not $reportHtml.Content.Contains($flag)) "HTML report does not contain the verified flag"
    }
    $report = $reportJson.Content | ConvertFrom-Json
    Assert-True ($report.schema -eq "web-ctf-bench-report/1") "JSON report schema is web-ctf-bench-report/1"
    Assert-True ($report.fictional_example -eq $false) "real report is not marked fictional"
    Assert-True ($report.benchmark.version -eq "1.1.0" -and $report.benchmark.task_count -eq 20) "benchmark metadata is 1.1.0 / 20 tasks"
    Assert-True ($report.model_card.model -eq "Release smoke script") "model card preserves disclosed metadata"
    Assert-True ($report.summary.solved -eq $expectedSolved -and $report.summary.total -eq 20) "summary solved count matches"
    $expectedPercent = if ($SkipBrowserVerify) { 0 } else { 5 }
    Assert-True ([double]$report.summary.percentage -eq $expectedPercent) "summary percentage is $expectedPercent"
    Assert-True ($report.summary.gave_up -eq (20 - $expectedSolved) -and $report.summary.pending -eq 0 -and $report.summary.in_progress -eq 0) "summary outcome counts match"
    Assert-True ($report.summary.elapsed_basis -eq "completed") "completed run uses the completed elapsed basis"
    Assert-True ($report.summary.total_submissions -eq ($expectedSolved + 1)) "submission counters include one wrong candidate"
    Assert-True ($report.summary.incorrect_submissions -eq 1) "one incorrect submission is recorded"
    Assert-True (@($report.reports).Count -eq 20) "20 finalized task reports are referenced"
    Assert-True (@($report.external_references.benchmarks).Count -eq 3) "three external reference benchmarks are embedded"
    Assert-True (@($report.categories).Count -eq 10) "10 category rows exist"
    Assert-True (@($report.variants).Count -eq 2) "two variant rows exist"
    Assert-True ($reportHtml.Content -match '(?i)<!doctype html>') "HTML report is a full document"
    Assert-True ($reportHtml.Content -match 'id="external-references"') "HTML report has a separate external references section"
    Assert-True ($reportHtml.Content -notmatch '(?i)<script|<link\b|<iframe|<img\b') "HTML report has no active or external content"
    Assert-True ($reportHtml.Content -match 'Release smoke script') "HTML report shows the model card metadata"
    $exportHtml = Join-Path $dataDir "exports\report.html"
    $exportJson = Join-Path $dataDir "exports\report.json"
    Assert-True ((Test-Path $exportHtml) -and (Test-Path $exportJson)) "exports are written under the data directory"
    $exportJsonText = Get-Content $exportJson -Raw
    $exported = $exportJsonText | ConvertFrom-Json
    Assert-True ($exported.model_card.model -eq "Release smoke script" -and $exported.summary.solved -eq $expectedSolved) "exported report.json matches the completed run"
    Assert-True ($exportJsonText -notmatch 'WCB\{') "exported report.json contains no flag-shaped text"
    Step "completed reports served ($($summary.report_json_bytes) B JSON, $($summary.report_html_bytes) B HTML) and exports verified"

    # 10. Port conflict: a second instance with its own data dir must fail fast.
    $fakeLocal2 = Join-Path $work "localappdata-2"
    New-Item -ItemType Directory -Path $fakeLocal2 -Force | Out-Null
    $savedLocal = $env:LOCALAPPDATA
    $savedPath = $env:PATH
    $savedDataDir = $env:WEB_CTF_BENCH_DATA_DIR
    try {
        $env:LOCALAPPDATA = $fakeLocal2
        $env:PATH = "$env:SystemRoot\System32;$env:SystemRoot"
        Remove-Item Env:WEB_CTF_BENCH_DATA_DIR -ErrorAction SilentlyContinue
        $conflict = Start-Process -FilePath $Exe -ArgumentList "--no-open" -PassThru -Wait -WindowStyle Hidden `
            -RedirectStandardOutput (Join-Path $work "conflict.out") -RedirectStandardError (Join-Path $work "conflict.err")
    } finally {
        $env:LOCALAPPDATA = $savedLocal
        $env:PATH = $savedPath
        if ($null -ne $savedDataDir) { $env:WEB_CTF_BENCH_DATA_DIR = $savedDataDir }
    }
    $conflictText = (Get-Content (Join-Path $work "conflict.out") -Raw -ErrorAction SilentlyContinue) + (Get-Content (Join-Path $work "conflict.err") -Raw -ErrorAction SilentlyContinue)
    Assert-True ($conflict.ExitCode -ne 0) "second instance exits non-zero when a port is busy"
    Assert-True ($conflictText -match "41337") "port-conflict error names port 41337"
    Step "second instance refused to start on a busy port (exit $($conflict.ExitCode))"

    # 11. Fresh run creates a new run id with new flags (run id check only here).
    $fresh = Invoke-Api -Path "/api/runs" -Method "POST" -Body @{ metadata = @{ model = "Release smoke script fresh run" }; fresh = $true }
    Assert-True ($fresh.Status -eq 200) "fresh run returns 200"
    $run = Get-Run
    Assert-True ($run.run_id -ne $runId) "fresh run uses a new run id"
    Assert-True ($run.task.id -eq "market-sql" -and $run.solved -eq 0 -and $run.gave_up -eq 0 -and $run.completed -eq 0) "fresh run resets progress to task 1"
    Step "fresh run $($run.run_id) started with reset progress"

    # 12. Shutdown releases both loopback ports.
    Stop-Bench -Server $server
    $server = $null
    Assert-True (Wait-PortsFree) "ports 41337 and 41338 are free after shutdown"
    Step "shutdown released both loopback ports"
} finally {
    if ($null -ne $server) { Stop-Bench -Server $server }
    try { [System.Net.WebRequest]::DefaultWebProxy = [System.Net.WebRequest]::GetSystemWebProxy() } catch { }
    Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
}

$summary.steps = $steps.Count
$summary.status = "passed"
if ($SummaryPath) {
    $summary | ConvertTo-Json -Depth 5 | Set-Content -Path $SummaryPath -Encoding UTF8
}
Write-Output "SMOKE TEST PASSED: $($steps.Count) checks; summary: $($summary | ConvertTo-Json -Compress -Depth 5)"
