# ScriptBlock body for Register-ArgumentCompleter -Native (reconstructed template:
# the release zip shipped without completions/powershell.ps1; @DATA@ is replaced by
# the completions hashtable variable at generation time).
param($wordToComplete, $commandAst)

$completions = @DATA@
$tokens = @($commandAst.CommandElements | Select-Object -Skip 1 | ForEach-Object { $_.ToString() })
if ($tokens.Count -gt 0) {
    # the last token is the word being completed; walk everything before it
    $tokens = $tokens[0..($tokens.Count - 2)]
}

# descend into subcommand contexts for the already-typed path
$path = @()
$entry = $completions[""]
$previousTakesValue = $false
$previousFlag = $null
foreach ($token in $tokens) {
    if ($previousFlag -and $previousFlag.takesValue) {
        # this token is the flag's value; consume it and keep the same context
        $previousFlag = $null
        continue
    }
    if ($token.StartsWith('-')) {
        $bare = $token.TrimStart('-')
        $previousFlag = $entry["flags"] | Where-Object { $_.name -eq $bare -or $_.forms -contains $token -or ($_.negation -and $_.negation -eq $token) } | Select-Object -First 1
        continue
    }
    $next = $entry["subcommands"] | Where-Object { $_.name -eq $token } | Select-Object -First 1
    if ($next) {
        $path += $token
        $entry = $completions[($path -join ' ')]
    }
}

$candidates = @()
if ($previousFlag -and $previousFlag.takesValue -and $previousFlag.values) {
    foreach ($value in $previousFlag.values) {
        if ($value.StartsWith($wordToComplete)) { $candidates += $value }
    }
}
elseif ($wordToComplete.StartsWith('-')) {
    foreach ($flag in $entry["flags"]) {
        foreach ($form in $flag.forms) {
            if ($form.StartsWith($wordToComplete)) { $candidates += $form }
        }
        if ($flag.negation -and $flag.negation.StartsWith($wordToComplete)) { $candidates += $flag.negation }
    }
}
else {
    foreach ($sub in $entry["subcommands"]) {
        if ($sub.name.StartsWith($wordToComplete)) { $candidates += $sub.name }
    }
}

$candidates | Select-Object -Unique
