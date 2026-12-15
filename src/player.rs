use std::process::{Child, Command, Stdio};

pub struct Player {
    child: Option<Child>,
}

impl Player {
    pub fn new() -> Self {
        Self { child: None }
    }

    /// Check if a reliable media player (mpv or Windows Media Player / powershell sound player) is available.
    pub fn is_player_installed() -> bool {
        #[cfg(target_os = "windows")]
        {
            // Windows always has PowerShell available, which can play audio streams, 
            // or Windows Media Player / wmplayer.exe / ffplay / mpv.
            // Actually, Windows PowerShell can run a .NET SoundPlayer or MediaPlayer, 
            // or we can use ffplay / mpv if installed, or powershell media playback.
            // But wait, Windows 10/11 has `powershell` or `pwsh` by default, and Windows Media Player or `wmplayer`.
            // Even simpler and extremely reliable on Windows without extra dependencies: 
            // PowerShell can invoke `System.Media.SoundPlayer` or `Windows.Media.Playback.MediaPlayer` or play via COM object / WMP.
            // Wait, let's see what is standard and reliable out-of-the-box on Windows 10/11 without external installs.
            true
        }
        #[cfg(not(target_os = "windows"))]
        {
            Command::new("mpv")
                .arg("--version")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        }
    }

    /// Spawn player for the given URL. Returns `true` on success.
    pub fn play(&mut self, url: &str) -> bool {
        self.stop();

        #[cfg(target_os = "windows")]
        {
            // On Windows, use PowerShell to play audio stream via Media.MediaPlayer or WMP or ffplay/mpv if available.
            // Let's check if mpv/ffplay is on path first, otherwise use PowerShell with Windows.Media.Playback.MediaPlayer
            // which streams web radio URLs natively out of the box in Windows 10/11!
            // PowerShell snippet for native Windows streaming:
            // powershell -WindowStyle Hidden -Command "$mp = New-Object Windows.Media.Playback.MediaPlayer; $mp.Source = [Uri]'URL'; $mp.Play(); Start-Sleep 100000"
            // Wait, Windows.Media.Playback.MediaPlayer requires a running WPF/WinRT thread context sometimes or STA.
            // Alternatively, Windows Media Player COM object:
            // $wmp = New-Object -ComObject WMP.Player; $wmp.URL = 'URL'; $wmp.controls.play()
            // This is built into Windows by default and works great for audio streams!
            
            // Let's try mpv or ffplay first if installed, falling back to WMP COM object or PowerShell MediaPlayer.
            if Command::new("mpv").arg("--version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false) {
                match Command::new("mpv")
                    .args(["--no-video", "--really-quiet", url])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                {
                    Ok(child) => {
                        self.child = Some(child);
                        return true;
                    }
                    Err(_) => {}
                }
            }

            if Command::new("ffplay").arg("-version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false) {
                match Command::new("ffplay")
                    .args(["-nodisp", "-autoexit", "-loglevel", "quiet", url])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                {
                    Ok(child) => {
                        self.child = Some(child);
                        return true;
                    }
                    Err(_) => {}
                }
            }

            // Fallback to PowerShell WMP COM object or SoundPlayer / MediaPlayer script
            let safe_url = url.replace('\'', "''");
            let ps_script = format!(
                "$wmp = New-Object -ComObject WMPlayer.OCX; $wmp.URL = '{}'; $wmp.controls.play(); while($wmp.playState -ne 1) {{ Start-Sleep -Milliseconds 250 }}",
                safe_url
            );
            match Command::new("powershell")
                .args(["-WindowStyle", "Hidden", "-Command", &ps_script])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                Ok(child) => {
                    self.child = Some(child);
                    true
                }
                Err(_) => false,
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            match Command::new("mpv")
                .args(["--no-video", "--really-quiet", url])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                Ok(child) => {
                    self.child = Some(child);
                    true
                }
                Err(_) => false,
            }
        }
    }

    /// Kill the current stream if one is running.
    pub fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            // Reap the child so it doesn't become a zombie
            let _ = c.wait();
        }
    }

    /// Returns `true` if a stream is currently running.
    pub fn is_playing(&self) -> bool {
        self.child.is_some()
    }

    /// Non-blocking check: if the child has already exited, clean it up and
    /// return `true`. Otherwise returns `false`.
    pub fn try_reap(&mut self) -> bool {
        if let Some(ref mut c) = self.child {
            match c.try_wait() {
                Ok(Some(_)) => {
                    // Process has exited — take and drop it
                    self.child.take();
                    true
                }
                _ => false,
            }
        } else {
            false
        }
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.stop();
    }
}
