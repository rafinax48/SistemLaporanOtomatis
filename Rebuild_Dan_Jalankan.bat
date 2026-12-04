@echo off
title Rebuild & Jalankan Sistem Laporan (Mode Ringan)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\start_production.ps1" -ForceRebuild
