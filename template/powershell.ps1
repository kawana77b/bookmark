function __bm {
  param (
  )

  $p = (bookmark get)
  if ($p) {
    if (Test-Path -LiteralPath $p) {
      Set-Location -LiteralPath $p
    }
  }
}

function __bma {
  param (
  )

  bookmark add
}

Set-Alias bm __bm
Set-Alias bma __bma