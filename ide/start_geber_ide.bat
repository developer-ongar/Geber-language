@echo off
cd /d "%~dp0.."
py ide\geber_ide.py
if errorlevel 1 python ide\geber_ide.py
