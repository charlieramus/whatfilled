#Requires -Version 5.1
<#
Starts whatfilled-window.exe from a folder, checks what it shows, and closes it. Used by
.github\workflows\release.yml.

    scripts\try-window.ps1 -Folder app                    the start screen
    scripts\try-window.ps1 -Folder app -Read C            also reads a drive (an admin prompt shows)
    scripts\try-window.ps1 -Folder app -WithoutWebView2   the message on a Windows without WebView2

It writes numbers only, and no names of files.
#>
param([Parameter(Mandatory)][string]$Folder, [string]$Read, [switch]$WithoutWebView2)

Set-StrictMode -Version 2
$ErrorActionPreference = 'Stop'
Add-Type @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class Screen {
    delegate bool Each(IntPtr window, IntPtr extra);
    [DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr extra);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr window, Each each, IntPtr extra);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr window, StringBuilder text, int size);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr window, StringBuilder text, int size);
    [DllImport("user32.dll")] static extern bool PostMessage(IntPtr window, uint message, IntPtr a, IntPtr b);
    // The first window of this process with this class, or zero.
    public static IntPtr Find(int process, string name) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((window, _) => {
            uint owner; GetWindowThreadProcessId(window, out owner);
            StringBuilder text = new StringBuilder(64); GetClassName(window, text, 64);
            if (owner != process || text.ToString() != name) return true;
            found = window; return false;
        }, IntPtr.Zero);
        return found;
    }
    public static string[] Texts(IntPtr window) {
        List<string> all = new List<string>();
        Each add = (part, _) => { StringBuilder text = new StringBuilder(1024); GetWindowText(part, text, 1024); if (text.Length > 0) all.Add(text.ToString()); return true; };
        add(window, IntPtr.Zero); EnumChildWindows(window, add, IntPtr.Zero);
        return all.ToArray();
    }
    public static void Close(IntPtr window) { PostMessage(window, 0x10, IntPtr.Zero, IntPtr.Zero); }
}
'@

# Asks again and again until there is an answer.
function Wait-For([string]$What, [int]$Seconds, [scriptblock]$Find) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ($clock.Elapsed.TotalSeconds -lt $Seconds) {
        $found = & $Find
        if ($found) { Write-Host "$What after $([math]::Round($clock.Elapsed.TotalSeconds, 1)) s"; return $found }
        if ($program.HasExited) { throw "It ended with $($program.ExitCode) before: $What" }
        Start-Sleep -Milliseconds 100
    }
    # What the window shows instead: its own words only, without anything that looks like a path.
    if (Get-Variable screen -ErrorAction SilentlyContinue) {
        $shown = $screen.FindAll('Descendants', [Windows.Automation.Condition]::TrueCondition) |
            ForEach-Object { $_.Current.Name } | Where-Object { $_ -and $_ -notmatch '[\\/:]' } | Select-Object -Unique -First 30
        Write-Host "The window shows: $($shown -join ' | ')"
    }
    Write-Host "The helper is $(if (Get-Process whatfilled-helper -ErrorAction SilentlyContinue) { 'running' } else { 'not running' })."
    throw "Not within $Seconds s: $What"
}

$program = Start-Process (Join-Path (Resolve-Path $Folder) 'whatfilled-window.exe') -PassThru
[void]$program.Handle # Or the exit code gets lost.
try {
    if ($WithoutWebView2) {
        $window = Wait-For 'the message' 30 { $found = [Screen]::Find($program.Id, '#32770'); if ($found -ne [IntPtr]::Zero) { $found } }
        $texts = [Screen]::Texts($window)
        $texts
        if (-not ($texts -match 'WebView2')) { throw 'The message does not name WebView2.' }
        $expected = 1
    } else {
        $window = Wait-For 'the window' 60 { $found = [Screen]::Find($program.Id, 'Tauri Window'); if ($found -ne [IntPtr]::Zero) { $found } }
        Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
        $screen = [Windows.Automation.AutomationElement]::FromHandle($window)
        $named = { param($name) $screen.FindFirst('Descendants', (New-Object Windows.Automation.PropertyCondition ([Windows.Automation.AutomationElement]::NameProperty, $name))) }
        $letter = if ($Read) { $Read } else { 'C' }
        $press = Wait-For "the button for ${letter}:" 60 {
            $name = New-Object Windows.Automation.PropertyCondition ([Windows.Automation.AutomationElement]::NameProperty, "Read ${letter}:")
            foreach ($found in $screen.FindAll('Descendants', $name)) {
                $can = $null # The text inside the button has the same name, but can't be pressed.
                if ($found.Current.IsEnabled -and $found.TryGetCurrentPattern([Windows.Automation.InvokePattern]::Pattern, [ref]$can)) { return $can }
            }
        }
        if ($Read) {
            $press.Invoke()
            [void](Wait-For 'the answer' 300 { & $named 'Back to the start' })
            $byId = { param($id) $screen.FindFirst('Descendants', (New-Object Windows.Automation.PropertyCondition ([Windows.Automation.AutomationElement]::AutomationIdProperty, $id))) }
            Wait-For 'the total' 30 { $found = & $byId 'answer'; if ($found -and $found.Current.Name -match 'arrived') { $found.Current.Name } }
            $places = Wait-For 'the list of places' 30 { $found = & $byId 'arrived'; if ($found) { $found.FindAll('Children', [Windows.Automation.Condition]::TrueCondition).Count } }
            "$places lines in the list"
        }
        $expected = 0
    }
    [Screen]::Close($window)
    if (-not $program.WaitForExit(20000)) { throw 'It does not close.' }
    if ($program.ExitCode -ne $expected) { throw "It ended with $($program.ExitCode)." }
    if (Get-Process whatfilled-helper -ErrorAction SilentlyContinue) { throw 'The helper is still running.' }
    "closed with $expected, as expected"
} finally {
    if (-not $program.HasExited) { $program.Kill() }
}
