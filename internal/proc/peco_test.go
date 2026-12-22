package proc

import (
	"os"
	"path/filepath"
	"runtime"
	"testing"
)

func TestExecPeco(t *testing.T) {
	if runtime.GOOS == "windows" {
		t.Skip("uses a shell script as a fake peco")
	}

	tests := []struct {
		name    string
		script  string
		want    string
		wantErr bool
	}{
		{"selected", "head -n 1", "/a b ", false},
		{"canceled", "exit 1", "", false},
		{"failed", "echo broken >&2; exit 1", "", true},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			dir := t.TempDir()
			script := "#!/bin/sh\n" + tt.script + "\n"
			if err := os.WriteFile(filepath.Join(dir, CMD_PECO), []byte(script), 0o755); err != nil {
				t.Fatal(err)
			}
			t.Setenv("PATH", dir+string(os.PathListSeparator)+os.Getenv("PATH"))

			got, err := ExecPeco([]byte("/a b \n/c"))
			if got != tt.want || (err != nil) != tt.wantErr {
				t.Errorf("ExecPeco() = %q, %v; want %q, error %v", got, err, tt.want, tt.wantErr)
			}
		})
	}
}
