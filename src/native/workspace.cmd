@echo off
setlocal
set "app=%~dp0target\release\kaleidos.exe"
if not exist "%app%" (
  echo Run npm.cmd run build:desktop at the repository root first.
  exit /b 1
)
"%app%" --workspace %*
