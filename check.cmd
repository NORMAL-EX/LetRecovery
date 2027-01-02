@echo off
rem LetRecovery (c) 2026-present LetRecovery Team (Cloud-PE Dev.). License: Apache 2.0 with additional terms, see LICENSE.
rem Formats the code, then builds and tests everything. The result is one zip in check-results.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0tools\check.ps1" %*
set "code=%errorlevel%"
rem Keep the window open when started by double-click.
echo %cmdcmdline% | find /i "%~nx0" >nul && pause
exit /b %code%
