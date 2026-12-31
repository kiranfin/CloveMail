# Writes THIRD-PARTY-LICENSES.txt: every crate that is built into Clove Mail and the fonts, with
# their license texts. Run it after a change of dependencies; tests.yml fails if the file is stale.
#   powershell -ExecutionPolicy Bypass -File installer\licenses.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
Set-Location $root
$windows = 'x86_64-pc-windows-msvc'
# cargo writes UTF-8, which Windows PowerShell 5 would otherwise read in the code page of the
# console and garble the names of authors.
[Console]::OutputEncoding = New-Object Text.UTF8Encoding $false

function Read-Text($path) {
    ([IO.File]::ReadAllText($path) -replace "`r`n?", "`n").Trim()
}

$metadata = cargo metadata --format-version 1 --locked --filter-platform $windows | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'cargo metadata failed' }
# Only what ends up in the program: no crates for tests or for building it.
$built = cargo tree --locked -p clove-app --target $windows -e normal --prefix none --format '{p}'
if ($LASTEXITCODE -ne 0) { throw 'cargo tree failed' }
$wanted = @{}
foreach ($line in $built) {
    $name, $version = ($line -split ' ')[0, 1]
    $wanted["$name $($version.TrimStart('v'))"] = $true
}

# The same text is printed once, with everything it covers above it.
$texts = New-Object Collections.Specialized.OrderedDictionary ([StringComparer]::Ordinal)
function Add-Text($text, $owner) {
    if (-not $texts.Contains($text)) { $texts[$text] = New-Object Collections.Generic.List[string] }
    $texts[$text].Add($owner)
}

# By the bytes of the names: PowerShell 5 and 7 sort words in different ways, and both have to
# write the same file.
function Get-Ordered($items, [scriptblock]$key) {
    $byKey = New-Object 'Collections.Generic.SortedDictionary[string,object]' ([StringComparer]::Ordinal)
    foreach ($item in $items) { $byKey.Add((& $key $item), $item) }
    @($byKey.Values)
}

$used = $metadata.packages | Where-Object { $_.source -and $wanted["$($_.name) $($_.version)"] }
$crates = Get-Ordered $used { param($crate) "$($crate.name) $($crate.version)" }
$list = New-Object Collections.Generic.List[string]
foreach ($crate in $crates) {
    $owner = "$($crate.name) $($crate.version)"
    $by = if ($crate.authors) { " by $($crate.authors -join ', ')" } else { '' }
    $list.Add("$owner ($($crate.license))$by")
    $folder = Split-Path $crate.manifest_path
    $found = Get-ChildItem $folder -File |
        Where-Object { $_.Name -match '^(LICEN[CS]E|COPYING|NOTICE|UNLICENSE|COPYRIGHT)' }
    $files = Get-Ordered $found { param($file) $file.Name }
    foreach ($file in $files) { Add-Text (Read-Text $file.FullName) $owner }
}
foreach ($font in 'Figtree', 'Geist') {
    Add-Text (Read-Text "$root\crates\clove-app\assets\fonts\OFL-$font.txt") "Font $font"
}

$out = New-Object Text.StringBuilder
function Add-Line($line) { [void]$out.Append($line).Append("`n") }
Add-Line 'Clove Mail is built from the work of others. This file is written by installer/licenses.ps1.'
Add-Line ''
Add-Line 'SQLite, which is built in, is in the public domain.'
Add-Line 'The source of every crate, unchanged, is on https://crates.io.'
Add-Line 'A crate without a license file of its own is used under the license named beside it, whose'
Add-Line 'text appears below with other crates.'
Add-Line ''
Add-Line "== Crates ($($crates.Count)) =="
Add-Line ''
foreach ($line in $list) { Add-Line $line }
foreach ($entry in $texts.GetEnumerator()) {
    Add-Line ''
    Add-Line ('=' * 80)
    Add-Line ($entry.Value -join ', ')
    Add-Line ('=' * 80)
    Add-Line ''
    Add-Line $entry.Key
}
[IO.File]::WriteAllText("$root\THIRD-PARTY-LICENSES.txt", $out.ToString(),
    (New-Object Text.UTF8Encoding $false))
"$($crates.Count) crates, $($texts.Count) texts"
