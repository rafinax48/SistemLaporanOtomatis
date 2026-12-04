@echo off
title Sistem Laporan Praktikum UAD (Tauri Dev Mode)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\run_tauri.ps1" -Dev
