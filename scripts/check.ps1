#!/usr/bin/env pwsh
# 本地检查：格式化、debug 构建、测试、rustdoc 与项目代码 Clippy。

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    Write-Host '== rustfmt =='
    Get-ChildItem src -Recurse -Filter *.rs | ForEach-Object {
        & rustfmt --edition 2024 --config skip_children=true --check $_.FullName
        if ($LASTEXITCODE -ne 0) {
            throw "rustfmt 检查失败：$($_.FullName)"
        }
    }

    function Invoke-Cargo {
        param([string]$Label, [string[]]$Arguments)
        Write-Host "== $Label =="
        & cargo @Arguments
        if ($LASTEXITCODE -ne 0) {
            throw "$Label 失败"
        }
    }

    Invoke-Cargo 'debug 构建' @('build', '--offline', '--color', 'never')
    Invoke-Cargo '测试' @('test', '--offline', '--color', 'never')

    $oldRustdocFlags = $env:RUSTDOCFLAGS
    $env:RUSTDOCFLAGS = if ($oldRustdocFlags) { "$oldRustdocFlags -D warnings" } else { '-D warnings' }
    try {
        Invoke-Cargo 'rustdoc' @(
            'doc', '--no-deps', '--document-private-items', '--offline', '--color', 'never'
        )
    } finally {
        if ($null -eq $oldRustdocFlags) {
            Remove-Item Env:RUSTDOCFLAGS -ErrorAction SilentlyContinue
        } else {
            $env:RUSTDOCFLAGS = $oldRustdocFlags
        }
    }

    Write-Host '== Clippy（仅检查本项目代码）=='
    $clippy = @(
        & cargo clippy --all-targets --offline --color never --message-format=short 2>&1 |
            ForEach-Object { "$_" }
    )
    if ($LASTEXITCODE -ne 0) {
        $clippy | Write-Host
        throw 'cargo clippy 失败'
    }
    $warnings = $clippy | Where-Object {
        $_ -match '^(.+?):\d+:\d+: (?:warning|error):' -and
            $Matches[1] -notmatch 'upstream[\\/]fm-editor'
    }
    if ($warnings) {
        $warnings | Write-Host
        throw "项目代码有 $($warnings.Count) 条 Clippy 警告"
    }

    Write-Host '检查全部通过。'
} finally {
    Pop-Location
}
