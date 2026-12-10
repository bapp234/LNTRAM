# Submitting LNTRAM to WinGet (`microsoft/winget-pkgs`)

1. Copy the SHA256 hash from the latest GitHub Release `SHA256SUMS.txt` into `bapp234.LNTRAM.installer.yaml` (`InstallerSha256`).
2. Validate locally using WinGet CLI:
   ```powershell
   winget validate --manifest .\packaging\winget\
   ```
3. Submit a PR to `microsoft/winget-pkgs` placing these 3 files under:
   `manifests/b/bapp234/LNTRAM/<version>/`
   (or use `wingetcreate submit .\packaging\winget\`).
