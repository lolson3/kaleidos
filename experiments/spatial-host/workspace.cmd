@echo off
setlocal
set "app=%~dp0target\release\kaleidos-spatial-host.exe"
if not exist "%app%" (
  echo Run npm.cmd run build:spatial at the repository root first.
  exit /b 1
)
"%app%" %*
