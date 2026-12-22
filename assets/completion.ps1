Register-ArgumentCompleter -Native -CommandName gpm -ScriptBlock {
	param($wordToComplete, $commandAst, $cursorPosition)
	$words = @($commandAst.CommandElements |
			Where-Object { $_.Extent.EndOffset -lt $cursorPosition } |
			ForEach-Object {
				if ($_ -is [System.Management.Automation.Language.StringConstantExpressionAst]) { $_.Value }
				else { $_.Extent.Text }
			})
	gpm complete "--current=$wordToComplete" -- @words | ForEach-Object {
		$value, $help = $_ -split "`t", 2
		if (-not $help) { $help = $value }
		$text = if ($value -match '\s') { "'$($value -replace "'", "''")'" } else { $value }
		[System.Management.Automation.CompletionResult]::new($text, $value, 'ParameterValue', $help)
	}
}
