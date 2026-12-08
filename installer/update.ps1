param([Parameter(Mandatory=$true)][string]$WorkPath, [Parameter(Mandatory=$true)][string]$TargetExe, [int]$ParentProcessId, [switch]$NoRestart)
$ErrorActionPreference = 'Stop'
# Use only the modules bundled with this PowerShell instance; do not inherit module paths from another shell.
$env:PSModulePath = [IO.Path]::Combine($PSHOME, 'Modules')
$cacheAlias = [IO.Path]::GetFullPath((Join-Path $env:LOCALAPPDATA 'Daozai\Updates')).TrimEnd('\')
$workRoot = [IO.Path]::GetFullPath($WorkPath).TrimEnd('\')
$target = [IO.Path]::GetFullPath($TargetExe)
$targetDir = Split-Path $target -Parent
$staged = $null
$workChecked = $false
$replaced = $false
$exited = $false
function Test-LinkedPath([string]$PathToCheck) {
    $ancestor = [IO.Path]::GetFullPath($PathToCheck)
    while ($ancestor) {
        if ((Test-Path -LiteralPath $ancestor) -and ((Get-Item -LiteralPath $ancestor -Force).Attributes -band [IO.FileAttributes]::ReparsePoint)) { return $true }
        $ancestor = Split-Path $ancestor -Parent
    }
    return $false
}
function Assert-PlainPath([string]$PathToCheck) {
    if (Test-LinkedPath $PathToCheck) { throw 'The update directory must not contain directory links.' }
}
function Resolve-UpdateRoot([string]$Directory) {
    $path = [IO.Path]::GetFullPath($Directory)
    if ($path.Length -gt [IO.Path]::GetPathRoot($path).Length) { $path = $path.TrimEnd('\') }
    if (-not (Test-LinkedPath $path)) { return $path }
    # Windows PowerShell 5.1 的 Resolve-Path 不会展开父目录联接，按目录句柄取得最终路径。
    if (-not ('DaozaiUpdatePath' -as [type])) {
        Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.Win32.SafeHandles;
public static class DaozaiUpdatePath {
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    private static extern SafeFileHandle CreateFile(string path, uint access, uint share, IntPtr security,
        uint disposition, uint flags, IntPtr template);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    private static extern uint GetFinalPathNameByHandle(SafeFileHandle handle, StringBuilder name, uint size, uint flags);
    public static string Directory(string path) {
        using (var file = CreateFile(path, 0, 7, IntPtr.Zero, 3, 0x02000000, IntPtr.Zero)) {
            if (file.IsInvalid) throw new Win32Exception();
            var name = new StringBuilder(32768);
            uint size = GetFinalPathNameByHandle(file, name, (uint)name.Capacity, 0);
            if (size == 0) throw new Win32Exception();
            if (size >= name.Capacity) throw new System.IO.PathTooLongException();
            string result = name.ToString();
            if (result.StartsWith(@"\\?\UNC\", StringComparison.OrdinalIgnoreCase)) return @"\\" + result.Substring(8);
            if (result.StartsWith(@"\\?\", StringComparison.Ordinal) && result.Length > 5 && result[5] == ':') return result.Substring(4);
            return result;
        }
    }
}
'@
    }
    return [DaozaiUpdatePath]::Directory($path)
}
try {
    if (-not $workRoot.StartsWith($cacheAlias + '\', [StringComparison]::OrdinalIgnoreCase)) { throw 'The update cache directory is invalid.' }
    # 仅解析系统配置根和当前程序所在目录；专用缓存内的目录与目标文件继续逐项检查。
    $cacheRoot = Join-Path (Resolve-UpdateRoot $env:LOCALAPPDATA) 'Daozai\Updates'
    $workRoot = Join-Path $cacheRoot $workRoot.Substring($cacheAlias.Length + 1)
    Assert-PlainPath $workRoot
    $workChecked = $true
    $targetDir = Resolve-UpdateRoot $targetDir
    $target = Join-Path $targetDir ([IO.Path]::GetFileName($target))
    Assert-PlainPath $target
    if (-not (Test-Path -LiteralPath $target -PathType Leaf)) { throw 'The current executable was not found.' }
    $staged = Join-Path $targetDir ('daozai-update-' + [Guid]::NewGuid().ToString('N') + '.exe')
    $backup = Join-Path $workRoot 'previous.exe'
    $version = (Get-Content -LiteralPath (Join-Path $workRoot 'version.txt') -Raw).Trim()
    if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'The update version is invalid.' }
    $archive = Join-Path $workRoot 'update.zip'
    $expectedHash = (Get-Content -LiteralPath (Join-Path $workRoot 'hash.txt') -Raw).Trim()
    if ($expectedHash -notmatch '^[a-fA-F0-9]{64}$' -or (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash -ne $expectedHash) { throw 'Update package verification failed.' }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [IO.Compression.ZipFile]::OpenRead($archive)
    try {
        $name = 'Daozai-v' + $version + '-windows-x64/daozai.exe'
        $entries = @($zip.Entries | Where-Object {$_.FullName.Replace('\','/') -ceq $name})
        if ($entries.Count -ne 1 -or $entries[0].Length -gt 200MB) { throw 'The update package does not contain exactly one Daozai executable.' }
        [IO.Compression.ZipFileExtensions]::ExtractToFile($entries[0], $staged)
    } finally { $zip.Dispose() }
    $actual = [Diagnostics.FileVersionInfo]::GetVersionInfo($staged).FileVersion
    if ($actual -ne $version -and $actual -ne "$version.0") { throw 'The package version does not match the expected version.' }
    Set-Content -LiteralPath (Join-Path $workRoot 'ready') -Value 'ok'
    if ($ParentProcessId -gt 0) {
        $parent = Get-Process -Id $ParentProcessId -ErrorAction SilentlyContinue
        if ($parent -and -not $parent.WaitForExit(60000)) { throw 'Daozai has not exited yet. Please try again shortly.' }
    }
    $exited = $true
    # The cache may use EFS. Copy the backup first to avoid moving the old executable across encryption boundaries during the atomic replacement.
    [IO.File]::Copy($target, $backup, $true)
    [IO.File]::Replace($staged, $target, [NullString]::Value)
    $replaced = $true
    if (-not $NoRestart) { Start-Process -FilePath $target -WorkingDirectory $targetDir -WindowStyle Hidden }
    $key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Daozai'
    $registered = Get-ItemProperty -LiteralPath $key -ErrorAction SilentlyContinue
    $registeredDir = $null
    if ($registered -and $registered.InstallLocation) { try { $registeredDir = Resolve-UpdateRoot $registered.InstallLocation } catch { } }
    if ([string]::Equals($registeredDir, $targetDir, [StringComparison]::OrdinalIgnoreCase)) {
        Set-ItemProperty -LiteralPath $key -Name DisplayVersion -Value $version -ErrorAction SilentlyContinue
        # Count only Daozai's own files so software managers do not attribute the shared install folder's full size to Daozai.
        $own = @('daozai.exe','Uninstall.exe','LICENSE','THIRD_PARTY_NOTICES.txt') | ForEach-Object { Join-Path $targetDir $_ } | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf }
        $sizeKb = [int][Math]::Ceiling((($own | ForEach-Object { (Get-Item -LiteralPath $_).Length }) | Measure-Object -Sum).Sum / 1KB)
        if ($sizeKb -gt 0) { Set-ItemProperty -LiteralPath $key -Name EstimatedSize -Value $sizeKb -Type DWord -ErrorAction SilentlyContinue }
        # Keep the diagnostics shortcut current and remove its legacy Chinese label when it points to this install.
        try {
            $shell = New-Object -ComObject WScript.Shell
            $link = Join-Path ([Environment]::GetFolderPath('Programs')) 'Daozai Diagnostics.lnk'
            $shortcut = $shell.CreateShortcut($link)
            $shortcut.TargetPath = $target; $shortcut.Arguments = '--collect-diagnostics'
            $shortcut.WorkingDirectory = $targetDir; $shortcut.IconLocation = "$target,0"; $shortcut.Save()
            $legacyLink = Join-Path ([Environment]::GetFolderPath('Programs')) '收集岛仔诊断.lnk'
            if ((Test-Path -LiteralPath $legacyLink) -and $shell.CreateShortcut($legacyLink).TargetPath -eq $target) { Remove-Item -LiteralPath $legacyLink -Force }
        } catch { }
        foreach ($legacy in @('收集岛仔诊断.cmd', 'scripts\collect-diagnostics.ps1')) {
            try { $path = Join-Path $targetDir $legacy; if (Test-Path -LiteralPath $path -PathType Leaf) { Assert-PlainPath $path; Remove-Item -LiteralPath $path -Force } } catch { }
        }
        try { $scripts = Join-Path $targetDir 'scripts'; if ((Test-Path -LiteralPath $scripts) -and -not (Get-ChildItem -LiteralPath $scripts -Force)) { Remove-Item -LiteralPath $scripts -Force } } catch { }
    }
    # Clean up only this update's directory after confirming it is inside the dedicated cache.
    if ($workRoot.StartsWith($cacheRoot + '\', [StringComparison]::OrdinalIgnoreCase)) {
        try { Assert-PlainPath $workRoot; Remove-Item -LiteralPath $workRoot -Recurse -Force } catch { }
    }
} catch {
    $message = $_.Exception.Message
    if ($replaced -and (Test-Path -LiteralPath $backup)) { [IO.File]::Copy($backup, $target, $true) }
    if ($staged -and (Test-Path -LiteralPath $staged)) { Remove-Item -LiteralPath $staged -Force }
    if (-not $exited -or $NoRestart) {
        if ($workChecked) {
            $errorPath = Join-Path $workRoot 'error.txt'
            Assert-PlainPath $errorPath
            [IO.File]::WriteAllText($errorPath, $message)
            if ($NoRestart) {
                try {
                    $archive = Join-Path $workRoot 'update.zip'
                    Assert-PlainPath $archive
                    Remove-Item -LiteralPath $archive -Force -ErrorAction SilentlyContinue
                } catch { }
            }
        }
        exit 1
    }
    if ($exited) { Start-Process -FilePath $target -WorkingDirectory $targetDir -WindowStyle Hidden }
    Add-Type -AssemblyName System.Windows.Forms
    [System.Windows.Forms.MessageBox]::Show("Update failed: $message`r`nThe previous version is still available. Try again later or download the update in your browser.", 'Daozai Updater') | Out-Null
    exit 1
}
