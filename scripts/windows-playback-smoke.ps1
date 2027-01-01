# Invoked by windows-foundation-smoke.ps1 -Playback. It shares the host lock,
# installer helpers and isolated smoke identity, but never archives or changes
# the existing foundation data directory.
Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

function Assert-PlaybackRegistrationAbsent {
    $uninstallRoots = @(
        "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall",
        "HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall",
        "HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"
    )
    foreach ($root in $uninstallRoots) {
        if (-not (Test-Path -LiteralPath $root)) { continue }
        foreach ($entry in Get-ChildItem -LiteralPath $root -ErrorAction Stop) {
            $properties = Get-ItemProperty -LiteralPath $entry.PSPath -ErrorAction Stop
            $displayName = $properties.PSObject.Properties["DisplayName"]
            if ($entry.PSChildName -eq "com.fruitboard.desktop.foundation-smoke" -or
                ($null -ne $displayName -and $displayName.Value -eq "Fruitboard Foundation Smoke")) {
                throw "The foundation smoke installation already exists."
            }
        }
    }
}

function Get-PlaybackListenerOwnedBy {
    param([int]$Port, [int]$ApplicationPid)

    $listeners = @(Get-NetTCPConnection -State Listen -LocalAddress "127.0.0.1" -LocalPort $Port -ErrorAction SilentlyContinue)
    foreach ($listener in $listeners) {
        $processId = [int]$listener.OwningProcess
        $first = $true
        for ($depth = 0; $depth -lt 12 -and $processId -gt 0; $depth++) {
            $entry = Get-CimInstance Win32_Process -Filter "ProcessId = $processId" -ErrorAction SilentlyContinue
            if ($null -eq $entry) { break }
            if ($first -and $entry.Name -ne "msedgewebview2.exe") { break }
            if ($first) { $listenerExecutable = $entry.ExecutablePath }
            $first = $false
            if ([int]$entry.ParentProcessId -eq $ApplicationPid) {
                $runtime = [Diagnostics.FileVersionInfo]::GetVersionInfo($listenerExecutable)
                $version = "{0}.{1}.{2}.{3}" -f $runtime.FileMajorPart, $runtime.FileMinorPart, $runtime.FileBuildPart, $runtime.FilePrivatePart
                Write-Host "PLAYBACK_WEBVIEW2=$version"
                return $true
            }
            $processId = [int]$entry.ParentProcessId
        }
    }
    return $false
}

function Stop-PlaybackOwnedProcess {
    param([System.Diagnostics.Process]$Process, [switch]$CloseWindow)

    if ($null -eq $Process) { return }
    try {
        if (-not $Process.HasExited -and $CloseWindow) {
            $null = $Process.CloseMainWindow()
            $null = $Process.WaitForExit(10000)
        }
        if (-not $Process.HasExited) {
            # Only the process object started by this run is terminated.
            $Process.Kill()
            if (-not $Process.WaitForExit(5000)) { throw "Owned process did not exit." }
        }
    }
    finally { $Process.Dispose() }
}

function Invoke-InstalledPlaybackProbe {
    param(
        [string]$ApplicationPath,
        [string]$FixtureDirectory,
        [string]$CaptureDataDirectory,
        [string]$ProfileDirectory,
        [int]$Port
    )

    $probePath = Join-Path $resolvedRepositoryRoot "scripts\probe-installed-playback.mjs"
    foreach ($value in @($probePath, $FixtureDirectory)) {
        if ($value -match '["\r\n]') { throw "Invalid probe argument." }
    }

    $application = $null
    $probe = $null
    try {
        $start = [Diagnostics.ProcessStartInfo]::new()
        $start.FileName = $ApplicationPath
        $start.UseShellExecute = $false
        $start.RedirectStandardOutput = $true
        $start.RedirectStandardError = $true
        $start.EnvironmentVariables["LOCALAPPDATA"] = Join-Path $ProfileDirectory "LocalAppData"
        $start.EnvironmentVariables["APPDATA"] = Join-Path $ProfileDirectory "AppData"
        $start.EnvironmentVariables["FRUITBOARD_CAPTURE_DATA_DIR"] = $CaptureDataDirectory
        if (-not $hostedPlayback) {
            $start.EnvironmentVariables["WEBVIEW2_USER_DATA_FOLDER"] = Join-Path $ProfileDirectory "WebView2"
            $start.EnvironmentVariables["WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS"] = "--remote-debugging-port=$port --mute-audio"
        }
        $application = [Diagnostics.Process]::Start($start)
        $appOutput = $application.StandardOutput.ReadToEndAsync()
        $appErrors = $application.StandardError.ReadToEndAsync()
        $readyDeadline = [DateTime]::UtcNow.AddSeconds(90)
        $ready = $false
        while ([DateTime]::UtcNow -lt $readyDeadline -and -not $application.HasExited) {
            if (Get-PlaybackListenerOwnedBy -Port $port -ApplicationPid $application.Id) {
                $ready = $true
                break
            }
            Start-Sleep -Milliseconds 500
        }
        if (-not $ready) {
            if ($application.HasExited) { Write-Output "PLAYBACK_PROBE_FAILED=app-exited" }
            elseif (@(Get-NetTCPConnection -State Listen -LocalPort $Port -ErrorAction SilentlyContinue).Count) {
                Write-Output "PLAYBACK_PROBE_FAILED=listener-not-owned"
            }
            elseif (@(Get-CimInstance Win32_Process -Filter "Name = 'msedgewebview2.exe' AND ParentProcessId = $($application.Id)" -ErrorAction SilentlyContinue).Count) {
                Write-Output "PLAYBACK_PROBE_FAILED=webview-no-listener"
            }
            else { Write-Output "PLAYBACK_PROBE_FAILED=no-webview-child" }
            throw "Owned WebView listener did not become ready."
        }

        $probeStart = [Diagnostics.ProcessStartInfo]::new()
        $probeStart.FileName = $nodePath
        $probeStart.WorkingDirectory = $resolvedRepositoryRoot
        $probeStart.Arguments = '"{0}" {1} "{2}"' -f $probePath, $port, $FixtureDirectory
        $probeStart.UseShellExecute = $false
        $probeStart.RedirectStandardOutput = $true
        $probeStart.RedirectStandardError = $true
        $probe = [Diagnostics.Process]::Start($probeStart)
        $probeOutput = $probe.StandardOutput.ReadToEndAsync()
        $probeErrors = $probe.StandardError.ReadToEndAsync()
        # Includes the real 600-second session expiry. Never alter the clock or
        # bypass the application session limits for this installed test.
        if (-not $probe.WaitForExit(960000)) { throw "Playback probe timed out." }
        if ($probe.ExitCode -ne 0) {
            # Only report a fixed, recognized stage. Never relay raw stderr.
            $diagnostic = $probeErrors.Result.Trim()
            if ($diagnostic -match '^Playback check failed at (input|installed-shell|prepare(?:-(?:fixture-path|desktop-health|empty-roots|add-root|start-scan|scan-wait|scan-status|scan-completion|scan-failed|library-publish|enumerate-audio|find-audio|confirm-audio|verify-no-grant|navigate-project))?|permission|play|resume|replay|revoke|denied|missing|returned|revoked|navigation|expired|preservation)\.$') {
                Write-Output "PLAYBACK_PROBE_FAILED=$($Matches[1])"
            }
            throw "Playback probe failed."
        }
        if ($application.HasExited) {
            throw "Playback probe failed."
        }
        try {
            $result = $probeOutput.Result | ConvertFrom-Json -ErrorAction Stop
        }
        catch { throw "Playback probe returned invalid evidence." }
        if ($null -eq $result -or $result -isnot [pscustomobject] -or
            @($result.PSObject.Properties).Count -ne 1 -or $result.playback -ne "passed") {
            throw "Playback probe returned invalid evidence."
        }
    }
    finally {
        try { Stop-PlaybackOwnedProcess -Process $probe }
        finally { Stop-PlaybackOwnedProcess -Process $application -CloseWindow }
    }
}

if (-not $Playback -or $AnalysisJobs -or $NonInteractive) { throw "PLAYBACK_INVALID_MODE" }

$stage = "PREFLIGHT"
$lockAcquired = $false
$installAttempted = $false
$cleanupFailed = $false
$profileRoot = Join-Path ([IO.Path]::GetTempPath()) "fruitboard-playback-$runId"
$captureDataDirectory = Join-Path $profileRoot "FruitboardData"
$fixtureDirectory = Join-Path $runRoot "Playback Fixture"
$smokeLockOwner = New-FoundationSmokeLockOwner -RunId $runId -Purpose "windows-playback-smoke" -RunRoot $runRoot -InstallDirectory $installDirectory
try {
    Write-Output "PLAYBACK_STAGE=PREFLIGHT"
    Write-Output "PLAYBACK_WINDOWS=$([Environment]::OSVersion.Version.ToString())"
    Assert-ContainedPath -Candidate $profileRoot -Parent ([IO.Path]::GetTempPath())
    Assert-ContainedPath -Candidate $runRoot -Parent $evidenceRoot
    Assert-ContainedPath -Candidate $installDirectory -Parent $runRoot
    Assert-ContainedPath -Candidate $fixtureDirectory -Parent $runRoot
    Assert-NoReparsePath -Candidate ([IO.Path]::GetTempPath())
    if (Test-Path -LiteralPath $profileRoot) { throw "Capture profile already exists." }
    if (Test-Path -LiteralPath $runRoot) { throw "Run directory already exists." }
    # Check the nearest existing ancestor before creating any directories.
    $evidenceAncestor = $evidenceRoot
    while (-not (Test-Path -LiteralPath $evidenceAncestor)) {
        $parent = [IO.Directory]::GetParent($evidenceAncestor)
        if ($null -eq $parent) { throw "Evidence root has no existing ancestor." }
        $evidenceAncestor = $parent.FullName
    }
    Assert-NoReparsePath -Candidate $evidenceAncestor
    New-Item -ItemType Directory -Force -Path $evidenceRoot | Out-Null
    Assert-NoReparsePath -Candidate $evidenceRoot
    New-Item -ItemType Directory -Path $runRoot | Out-Null
    Assert-NoReparsePath -Candidate $runRoot

    # CreateNew makes lock acquisition atomic. Never reclaim a stale lock here,
    # because the existing recovery path can move shared data.
    $lockStream = [IO.File]::Open($smokeLockPath, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None)
    try {
        $writer = [IO.StreamWriter]::new($lockStream, [Text.Encoding]::UTF8)
        try { $writer.Write(($smokeLockOwner | ConvertTo-Json -Depth 4)); $writer.Flush() }
        finally { $writer.Dispose() }
    }
    finally { $lockStream.Dispose() }
    $lockAcquired = $true
    if (@(Get-FoundationSmokeLiveAppProcesses).Count -ne 0) { throw "A Fruitboard process is already running." }
    Assert-PlaybackRegistrationAbsent
    if ((Test-Path -LiteralPath $installDirectory) -or (Test-Path -LiteralPath $syntheticDataDirectory)) {
        throw "A shared smoke installation or data directory already exists."
    }

    $revision = (& git -C $resolvedRepositoryRoot rev-parse HEAD).Trim()
    if ($LASTEXITCODE -ne 0 -or $revision -notmatch '^[0-9a-f]{40}$') { throw "Source revision unavailable." }
    $dirty = @(& git -C $resolvedRepositoryRoot status --porcelain --untracked-files=no)
    if ($LASTEXITCODE -ne 0 -or $dirty.Count -ne 0) { throw "Tracked source must be clean." }
    $null = & git -C $resolvedRepositoryRoot ls-files --error-unmatch -- scripts/probe-installed-playback.mjs
    if ($LASTEXITCODE -ne 0) { throw "The playback probe must be tracked." }

    $installerDirectory = Join-Path $cargoTargetDirectory "release\bundle\nsis"
    $previousInstallers = @{}
    if (Test-Path -LiteralPath $installerDirectory) {
        Assert-NoReparsePath -Candidate $installerDirectory
        foreach ($file in Get-ChildItem -LiteralPath $installerDirectory -Filter "*.exe" -File) {
            Assert-NoReparsePath -Candidate $file.FullName
            $previousInstallers[$file.FullName] = "$($file.LastWriteTimeUtc.Ticks):$((Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash)"
        }
    }
    $port = Get-FreeTcpPort
    $hostedPlayback = $env:GITHUB_ACTIONS -eq "true" -and $env:RUNNER_ENVIRONMENT -eq "github-hosted"
    $stage = "BUILD"
    Write-Output "PLAYBACK_STAGE=BUILD"
    $buildStarted = [DateTime]::UtcNow
    $oldTarget = $env:CARGO_TARGET_DIR
    Push-Location $resolvedRepositoryRoot
    try {
        $env:CARGO_TARGET_DIR = $cargoTargetDirectory
        if ($hostedPlayback) {
            # Elevated WebView2 hosts ignore WEBVIEW2_* overrides. Supply
            # arguments through the one disposable smoke window's own config.
            # This temporary configuration never changes the app's manifests.
            $stage = "HOSTED_CONFIG"
            $configSource = Join-Path $resolvedRepositoryRoot "apps\desktop\src-tauri\tauri.package.conf.json"
            $config = Get-Content -LiteralPath $configSource -Raw | ConvertFrom-Json
            if ($config.identifier -ne "com.fruitboard.desktop.foundation-smoke" -or
                $config.app.windows.Count -ne 1 -or $config.app.windows[0].label -ne "main" -or
                $port -lt 1024 -or $port -gt 65535) { throw "Unexpected smoke configuration." }
            $window = $config.app.windows[0]
            $window | Add-Member -NotePropertyName additionalBrowserArgs -NotePropertyValue "--remote-debugging-port=$port --mute-audio"
            $window | Add-Member -NotePropertyName dataDirectory -NotePropertyValue "fruitboard-playback-$runId"
            $configFile = Join-Path $runRoot "playback-hosted.json"
            [IO.File]::WriteAllText($configFile, ($config | ConvertTo-Json -Depth 32), [Text.UTF8Encoding]::new($false))
            Write-Output "PLAYBACK_STAGE=HOSTED_CONFIG"
            $stage = "BUILD"
            & $nodePath (Join-Path $resolvedRepositoryRoot "scripts\prepare-foundation-sidecar.mjs")
            if ($LASTEXITCODE -ne 0) { throw "Playback sidecars failed." }
            & pnpm.cmd --filter "@fruitboard/desktop" exec tauri build --ci --no-sign --config $configFile --features "saved-project-details,scan-console,packaging-smoke,media-playback,media-enumeration,export-matcher" --bundles nsis -- --no-default-features
        }
        else {
            & pnpm.cmd package:windows:playback
        }
        if ($LASTEXITCODE -ne 0) { throw "Playback build failed." }
    }
    finally { $env:CARGO_TARGET_DIR = $oldTarget; Pop-Location }
    Assert-NoReparsePath -Candidate $installerDirectory
    $freshInstallers = @(Get-ChildItem -LiteralPath $installerDirectory -Filter "*.exe" -File | Where-Object {
        Assert-NoReparsePath -Candidate $_.FullName
        $fingerprint = "$($_.LastWriteTimeUtc.Ticks):$((Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash)"
        $_.LastWriteTimeUtc -ge $buildStarted.AddSeconds(-2) -and
            (-not $previousInstallers.ContainsKey($_.FullName) -or $previousInstallers[$_.FullName] -ne $fingerprint)
    })
    if ($freshInstallers.Count -ne 1) { throw "Expected exactly one fresh NSIS installer." }
    $installerPath = Join-Path $runRoot "Fruitboard Playback setup.exe"
    Copy-Item -LiteralPath $freshInstallers[0].FullName -Destination $installerPath
    if ((Get-AuthenticodeSignature -LiteralPath $installerPath).Status -ne [System.Management.Automation.SignatureStatus]::NotSigned) {
        throw "Expected an unsigned development installer."
    }
    $installerHash = (Get-FileHash -LiteralPath $installerPath -Algorithm SHA256).Hash
    $builtApplication = Join-Path $cargoTargetDirectory "release\fruitboard-desktop.exe"
    Assert-NoReparsePath -Candidate $builtApplication
    $builtHash = (Get-FileHash -LiteralPath $builtApplication -Algorithm SHA256).Hash
    # Fail before launch if the executable lacks the isolated data override.
    if (-not [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($builtApplication)).Contains("FRUITBOARD_CAPTURE_DATA_DIR")) {
        throw "Built executable lacks capture isolation."
    }

    $stage = "FIXTURE"
    Write-Output "PLAYBACK_STAGE=FIXTURE"
    New-Item -ItemType Directory -Path $profileRoot | Out-Null
    Assert-NoReparsePath -Candidate $profileRoot
    New-Item -ItemType Directory -Path $captureDataDirectory, (Join-Path $profileRoot "LocalAppData"), (Join-Path $profileRoot "AppData"), (Join-Path $profileRoot "WebView2"), $fixtureDirectory | Out-Null
    Assert-NoReparsePath -Candidate $fixtureDirectory
    $approvedFixture = Join-Path $resolvedRepositoryRoot "fixtures\parser-corpus\FIX-FL2026-SAMPLE.flp"
    Assert-NoReparsePath -Candidate $approvedFixture
    $fixturePath = Join-Path $fixtureDirectory "Phase8.flp"
    $fixtureHash = (Get-FileHash -LiteralPath $approvedFixture -Algorithm SHA256).Hash
    Copy-Item -LiteralPath $approvedFixture -Destination $fixturePath
    if ((Get-FileHash -LiteralPath $fixturePath -Algorithm SHA256).Hash -ne $fixtureHash) { throw "Fixture copy differs." }

    $stage = "INSTALL"
    Write-Output "PLAYBACK_STAGE=INSTALL"
    Assert-PlaybackRegistrationAbsent
    if (Test-Path -LiteralPath $installDirectory) { throw "Install directory already exists." }
    $stage = "RUN_INSTALLER"
    $installAttempted = $true
    Install-SmokePackage -InstallerPath $installerPath
    $stage = "INSTALLED_EXECUTABLE"
    $applicationPath = Join-Path $installDirectory "fruitboard-desktop.exe"
    Assert-NoReparsePath -Candidate $applicationPath
    $installedHash = (Get-FileHash -LiteralPath $applicationPath -Algorithm SHA256).Hash
    # Tauri marks the executable in the NSIS package, then restores the
    # compiler output. Require the exact marker and compare all other bytes.
    $stage = "NSIS_MARKER"
    $executableCheck = Join-Path $resolvedRepositoryRoot "scripts\lib\installed-playback-executable.mjs"
    & $nodePath $executableCheck $builtApplication $applicationPath $builtHash $installedHash
    if ($LASTEXITCODE -ne 0) { throw "Unexpected installed executable." }
    Write-Output "PLAYBACK_STAGE=NSIS_MARKER_VERIFIED"
    $stage = "INSTALLED_SIGNATURE"
    if ((Get-AuthenticodeSignature -LiteralPath $applicationPath).Status -ne [System.Management.Automation.SignatureStatus]::NotSigned) {
        throw "Expected an unsigned development application."
    }
    foreach ($sidecar in @("fruitboard-sidecar-smoke", "fruitboard-flp-parser")) {
        $stage = if ($sidecar -eq "fruitboard-sidecar-smoke") { "SMOKE_SIDECAR" } else { "PARSER_SIDECAR" }
        $installedSidecar = Join-Path $installDirectory "$sidecar.exe"
        $preparedSidecar = Join-Path $resolvedRepositoryRoot "apps\desktop\src-tauri\binaries\${sidecar}-x86_64-pc-windows-msvc.exe"
        Assert-NoReparsePath -Candidate $installedSidecar
        Assert-NoReparsePath -Candidate $preparedSidecar
        if ((Get-FileHash -LiteralPath $installedSidecar -Algorithm SHA256).Hash -ne
            (Get-FileHash -LiteralPath $preparedSidecar -Algorithm SHA256).Hash) {
            throw "Installed sidecar differs from prepared build."
        }
    }

    $stage = "PROBE"
    Write-Output "PLAYBACK_STAGE=PROBE"
    Invoke-InstalledPlaybackProbe -ApplicationPath $applicationPath -FixtureDirectory $fixtureDirectory -CaptureDataDirectory $captureDataDirectory -ProfileDirectory $profileRoot -Port $port
    $stage = "VERIFY"
    Write-Output "PLAYBACK_STAGE=VERIFY"
    Assert-NoReparsePath -Candidate $fixturePath
    if ((Get-FileHash -LiteralPath $fixturePath -Algorithm SHA256).Hash -ne $fixtureHash -or
        (Get-FileHash -LiteralPath $approvedFixture -Algorithm SHA256).Hash -ne $fixtureHash) {
        throw "Fixture bytes changed."
    }
}
catch { throw "PLAYBACK_FAILED_$stage" }
finally {
    try {
        if ($installAttempted -and (Test-Path -LiteralPath $installDirectory)) {
            try {
                Assert-NoReparsePath -Candidate $installDirectory
                Uninstall-SmokePackage
            }
            catch { $cleanupFailed = $true; Write-Output "PLAYBACK_STAGE=CLEANUP_FAILED" }
        }
    }
    finally {
        if ($lockAcquired) { Release-FoundationSmokeLock -LockPath $smokeLockPath -RunId $runId }
    }
    if ($cleanupFailed) { throw "PLAYBACK_FAILED_CLEANUP" }
}
$summary = [ordered]@{
    schemaVersion = 1
    status = "passed"
    sourceRevision = $revision
    installerSha256 = $installerHash
    compilerExecutableSha256 = $builtHash
    installedExecutableSha256 = $installedHash
    nsisMarkerVerified = $true
    approvedFixtureSha256 = $fixtureHash
    playback = "passed"
    sourceBytesUnchanged = $true
    isolatedProfileRetained = $true
    installationRemoved = $true
}
$summaryPath = Join-Path $runRoot "playback-summary.json"
$summary | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $summaryPath -Encoding utf8
Write-Output "PLAYBACK_SOURCE=$revision"
Write-Output "PLAYBACK_COMPILER_SHA256=$builtHash"
Write-Output "PLAYBACK_INSTALLER_SHA256=$installerHash"
Write-Output "PLAYBACK_EXECUTABLE_SHA256=$installedHash"
Write-Output "PLAYBACK_STAGE=PASSED"
