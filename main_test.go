package main

import (
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
)

// シェル関数が、選択されたディレクトリにだけ移動することを確かめる
func TestShellFunctions(t *testing.T) {
	if runtime.GOOS == "windows" {
		t.Skip("uses a shell script as a fake bookmark command")
	}

	shells := []struct{ name, file string }{
		{"bash", "template/bash.sh"},
		{"fish", "template/fish.fish"},
	}
	for _, sh := range shells {
		t.Run(sh.name, func(t *testing.T) {
			if _, err := exec.LookPath(sh.name); err != nil {
				t.Skipf("%s is not installed", sh.name)
			}
			script, err := tplFs.ReadFile(sh.file)
			if err != nil {
				t.Fatal(err)
			}

			root, err := filepath.EvalSymlinks(t.TempDir())
			if err != nil {
				t.Fatal(err)
			}
			home, start, target, bin := filepath.Join(root, "home"), filepath.Join(root, "start"), filepath.Join(root, "a b"), filepath.Join(root, "bin")
			for _, d := range []string{home, start, target, bin} {
				if err := os.Mkdir(d, 0o755); err != nil {
					t.Fatal(err)
				}
			}

			tests := []struct{ name, fake, want string }{
				{"selected", `echo "$TARGET"`, target},
				{"canceled", "echo", start},
				{"failed", "exit 1", start},
			}
			for _, tt := range tests {
				t.Run(tt.name, func(t *testing.T) {
					fake := "#!/bin/sh\n" + tt.fake + "\n"
					if err := os.WriteFile(filepath.Join(bin, "bookmark"), []byte(fake), 0o755); err != nil {
						t.Fatal(err)
					}

					cmd := exec.Command(sh.name, "-c", string(script)+"\n__bm\npwd\n")
					cmd.Dir = start
					cmd.Env = append(os.Environ(), "HOME="+home, "TARGET="+target,
						"PATH="+bin+string(os.PathListSeparator)+os.Getenv("PATH"))
					out, err := cmd.Output()
					if err != nil {
						t.Fatal(err)
					}
					if got := strings.TrimSpace(string(out)); got != tt.want {
						t.Errorf("moved to %q, want %q", got, tt.want)
					}
				})
			}
		})
	}
}
