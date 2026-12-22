package models

import (
	"os"
	"path/filepath"
	"runtime"
	"testing"
)

func TestDirectoryState(t *testing.T) {
	dir := t.TempDir()
	file := filepath.Join(dir, "file")
	if err := os.WriteFile(file, nil, 0o644); err != nil {
		t.Fatal(err)
	}

	tests := []struct {
		name    string
		path    string
		exists  bool
		missing bool
	}{
		{"directory", dir, true, false},
		{"not found", filepath.Join(dir, "none"), false, true},
		{"file", file, false, true},
		{"below a file", filepath.Join(file, "sub"), false, true},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			d := NewDirectory(tt.path)
			if got := d.Exists(); got != tt.exists {
				t.Errorf("Exists() = %v, want %v", got, tt.exists)
			}
			if got := d.IsMissing(); got != tt.missing {
				t.Errorf("IsMissing() = %v, want %v", got, tt.missing)
			}
		})
	}
}

// 権限不足で確認できないだけのディレクトリは、失われたと見なさない
func TestInaccessibleDirectoryIsNotMissing(t *testing.T) {
	if runtime.GOOS == "windows" || os.Getuid() == 0 {
		t.Skip("requires unix permissions and a non-root user")
	}
	parent := filepath.Join(t.TempDir(), "parent")
	dir := filepath.Join(parent, "dir")
	if err := os.MkdirAll(dir, 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.Chmod(parent, 0); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { os.Chmod(parent, 0o755) })

	if NewDirectory(dir).IsMissing() {
		t.Error("IsMissing() = true, want false")
	}
}
