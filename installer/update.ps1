param([Parameter(Mandatory=$true)][string]$WorkPath, [Parameter(Mandatory=$true)][string]$TargetExe, [int]$ParentProcessId, [switch]$NoRestart)
$ErrorActionPreference = 'Stop'
# Use only the modules bundled with this PowerShell instance; do not inherit module paths from another shell.
$env:PSModulePath = [IO.Path]::Combine($PSHOME, 'Modules')
$workRoot = [IO.Path]::GetFullPath($WorkPath).TrimEnd('\')
$target = [IO.Path]::GetFullPath($TargetExe)
$targetDir = Split-Path $target -Parent
$staged = $null
$workChecked = $false
$replaced = $false
$backupReady = $false
$exited = $false
function Invoke-WithFileRetry([scriptblock]$Operation) {
    for ($attempt = 0; ; $attempt++) {
        try { return (& $Operation) } catch {
            $code = $_.Exception.GetBaseException().HResult -band 0xffff
            # 文件扫描和退出中的进程可能暂时阻止读取或替换。
            if ($code -notin @(5,32,33,1175,1224) -or $attempt -ge 24) { throw }
            Start-Sleep -Milliseconds 250
        }
    }
}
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
    $parent = [IO.Path]::GetDirectoryName($workRoot)
    $cacheRoot = $null
    foreach ($base in @($env:LOCALAPPDATA, $env:APPDATA)) {
        try {
            if (-not [IO.Path]::IsPathRooted($base)) { continue }
            $alias = [IO.Path]::GetFullPath([IO.Path]::Combine($base, 'Daozai\Updates'))
        } catch { continue }
        if ([string]::Equals($parent, $alias, [StringComparison]::OrdinalIgnoreCase)) {
            $cacheRoot = Join-Path (Resolve-UpdateRoot $base) 'Daozai\Updates'
            break
        }
    }
    if (-not $cacheRoot) { throw 'The update cache directory is invalid.' }
    # 仅解析系统配置根和当前程序所在目录；专用缓存内的目录与目标文件继续逐项检查。
    $workRoot = Join-Path $cacheRoot ([IO.Path]::GetFileName($workRoot))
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
    $newHash = Invoke-WithFileRetry { (Get-FileHash -LiteralPath $staged).Hash }
    Set-Content -LiteralPath (Join-Path $workRoot 'ready') -Value 'ok'
    if ($ParentProcessId -gt 0) {
        $parent = Get-Process -Id $ParentProcessId -ErrorAction SilentlyContinue
        if ($parent -and -not $parent.WaitForExit(60000)) { throw 'Daozai has not exited yet. Please try again shortly.' }
    }
    $exited = $true
    # 缓存可能启用 EFS；先复制备份，避免原子替换时跨加密边界移动旧程序。
    Invoke-WithFileRetry { [IO.File]::Copy($target, $backup) }
    $oldHash = Invoke-WithFileRetry { (Get-FileHash -LiteralPath $target).Hash }
    if ((Invoke-WithFileRetry { (Get-FileHash -LiteralPath $backup).Hash }) -ne $oldHash) { throw 'Could not verify the backup of the previous version.' }
    $backupReady = $true
    Invoke-WithFileRetry { [IO.File]::Replace($staged, $target, [NullString]::Value) }
    $replaced = $true
    if ((Invoke-WithFileRetry { (Get-FileHash -LiteralPath $target).Hash }) -ne $newHash) { throw 'Could not verify the updated program.' }
    if (-not $NoRestart) {
        $app = Start-Process -FilePath $target -WorkingDirectory $targetDir -WindowStyle Hidden -PassThru
        if ($app.WaitForExit(2000) -and $app.ExitCode -ne 0) { throw 'The new version quit unexpectedly on launch.' }
    }
    if (-not [IO.File]::Exists($target)) { throw 'The updated program is no longer in its folder.' }
} catch {
    $message = $_.Exception.GetBaseException().Message
    if ($exited) {
        $original = $false
        try {
            Assert-PlainPath $target
            # 替换报错时也可能已丢失目标。先在同目录准备完整副本，再恢复原路径。
            if ($backupReady -and ($replaced -or -not [IO.File]::Exists($target))) {
                $restore = Join-Path $targetDir ('daozai-restore-' + [Guid]::NewGuid().ToString('N') + '.exe')
                try {
                    Assert-PlainPath $backup
                    Invoke-WithFileRetry { [IO.File]::Copy($backup, $restore) }
                    if ((Invoke-WithFileRetry { (Get-FileHash -LiteralPath $restore).Hash }) -ne $oldHash) { throw 'Could not verify the backup.' }
                    Invoke-WithFileRetry {
                        if ([IO.File]::Exists($target)) { [IO.File]::Replace($restore, $target, [NullString]::Value) }
                        else { [IO.File]::Move($restore, $target) }
                    }
                } finally { Remove-Item -LiteralPath $restore -Force -ErrorAction SilentlyContinue }
            }
            $original = [IO.File]::Exists($target) -and (-not $backupReady -or (Get-FileHash -LiteralPath $target).Hash -eq $oldHash)
        } catch { $message += "`r`nRestore failed: $($_.Exception.GetBaseException().Message)" }
        if ($original) {
            $message += "`r`nThe previous version is still available. Try again later. Location: $target"
            if (-not $NoRestart) {
                try { Start-Process -FilePath $target -WorkingDirectory $targetDir -WindowStyle Hidden }
                catch { $message += "`r`nCould not start automatically. Open Daozai yourself." }
            }
        } else {
            $message += "`r`nCould not confirm the previous version. Reinstall from the download page to: $targetDir"
            if ($backupReady -and [IO.File]::Exists($backup)) { $message += "`r`nBackup of the previous version: $backup" }
        }
    }
    if ($staged) { Remove-Item -LiteralPath $staged -Force -ErrorAction SilentlyContinue }
    if ($workChecked) {
        try {
            $errorPath = Join-Path $workRoot 'error.txt'
            Assert-PlainPath $errorPath
            [IO.File]::WriteAllText($errorPath, $message)
            if ($NoRestart) {
                $archive = Join-Path $workRoot 'update.zip'
                Assert-PlainPath $archive
                Remove-Item -LiteralPath $archive -Force -ErrorAction SilentlyContinue
            }
        } catch { }
    }
    if ($exited -and -not $NoRestart) {
        Add-Type -AssemblyName System.Windows.Forms
        [System.Windows.Forms.MessageBox]::Show("Update didn't finish: $message", 'Daozai Updater') | Out-Null
    }
    exit 1
}
# 附带的安装信息维护失败时，不回滚已启动的程序。
try {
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
} catch { }
# 只清理已经确认位于专用缓存内的本次更新目录。
if ($workRoot.StartsWith($cacheRoot + '\', [StringComparison]::OrdinalIgnoreCase)) {
    try { Assert-PlainPath $workRoot; Remove-Item -LiteralPath $workRoot -Recurse -Force } catch { }
}
