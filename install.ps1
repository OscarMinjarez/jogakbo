# Installs or updates Jogakbo on Windows:
#   irm https://raw.githubusercontent.com/OscarMinjarez/jogakbo/main/install.ps1 | iex
#
# $env:JOGAKBO_DIR: folder for the program. $env:JOGAKBO_URL: another repository.
& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    $tls12 = [Net.SecurityProtocolType]::Tls12
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor $tls12

    $url = if ($env:JOGAKBO_URL) { $env:JOGAKBO_URL } else { 'https://github.com/OscarMinjarez/jogakbo' }
    $folder = if ($env:JOGAKBO_DIR) { $env:JOGAKBO_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\jogakbo' }
    $file = 'jogakbo-windows-x86_64.exe'
    $program = Join-Path $folder 'jogakbo.exe'
    $new = "$program.new"
    $sums = "$program.sums"

    # Makes the program reachable by name in new terminals, leaving the rest of the Path as it was.
    function Add-ToPath($folder) {
        $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
        $path = [string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
        if (($path -split ';') -notcontains $folder) {
            $longer = ($path.TrimEnd(';'), $folder | Where-Object { $_ }) -join ';'
            $key.SetValue('Path', $longer, 'ExpandString')
            # changing any variable this way tells Windows to read them again
            [Environment]::SetEnvironmentVariable('JOGAKBO_INSTALLED', $null, 'User')
        }
        $key.Close()
        if (($env:Path -split ';') -notcontains $folder) { $env:Path += ";$folder" }
    }

    # The list of GitHub knows the latest version at once; the link can take some minutes, but it has
    # no limit of questions.
    function Find-Version {
        if ($url -match '^https://github\.com/(.+)$') {
            try {
                $list = "https://api.github.com/repos/$($Matches[1])/releases/latest"
                $tag = "$((Invoke-RestMethod $list -TimeoutSec 15 -UseBasicParsing).tag_name)"
                if ($tag -match '^v(\d+\.\d+\.\d+)$') { return $Matches[1] }
            } catch { }
        }
        Invoke-WebRequest "$url/releases/latest/download/version.txt" -OutFile $sums -UseBasicParsing
        "$(Get-Content $sums -TotalCount 1)".Trim()
    }

    # A running program cannot be replaced, but it can be renamed.
    function Move-OldProgram {
        Get-ChildItem $folder -Filter 'jogakbo.exe.old*' | Remove-Item -Force -ErrorAction SilentlyContinue
        if (Test-Path $program) { Move-Item $program "$program.old-$(Get-Random)" }
    }

    New-Item -ItemType Directory -Force $folder | Out-Null
    try {
        $version = Find-Version
        if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'jogakbo: unknown version' }

        $release = "$url/releases/download/v$version"
        Invoke-WebRequest "$release/SHA256SUMS" -OutFile $sums -UseBasicParsing
        Invoke-WebRequest "$release/$file" -OutFile $new -UseBasicParsing
        $line = Get-Content $sums | Where-Object { ($_ -split '\s+')[1] -eq $file }
        $actual = (Get-FileHash $new -Algorithm SHA256).Hash
        if (-not $line -or $actual -ne ($line -split '\s+')[0]) { throw "jogakbo: $file arrived damaged" }

        Move-OldProgram
        Move-Item $new $program
    } finally {
        Remove-Item $new, $sums -Force -ErrorAction SilentlyContinue
    }

    Write-Host "Jogakbo $version is in $program"
    if ($env:JOGAKBO_UPDATE) {
        Write-Host 'Close and open again the docks that are open. What jogakbo connect left sending changes by itself.'
    } else {
        Add-ToPath $folder
        Write-Host 'Open it with: jogakbo'
        Write-Host 'To see it on a tablet or another device that has it: jogakbo connect'
    }
}
