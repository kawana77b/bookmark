package database

import (
	"os"
	"path/filepath"
	"testing"

	"github.com/kawana77b/bookmark/internal/models"
)

func count(t *testing.T, dbPath string, add bool) int64 {
	t.Helper()
	db, err := Open(dbPath)
	if err != nil {
		t.Fatal(err)
	}
	sqlDB, err := db.DB()
	if err != nil {
		t.Fatal(err)
	}
	defer sqlDB.Close()

	if add {
		if err := db.Create(models.NewDirectory("/a")).Error; err != nil {
			t.Fatal(err)
		}
	}
	var n int64
	if err := db.Model(&models.Directory{}).Count(&n).Error; err != nil {
		t.Fatal(err)
	}
	return n
}

func TestInitializeKeepsExistingData(t *testing.T) {
	dbPath := filepath.Join(t.TempDir(), "sub", "data.db")
	if err := Initialize(dbPath); err != nil {
		t.Fatal(err)
	}
	count(t, dbPath, true)

	if err := Initialize(dbPath); err != nil {
		t.Fatal(err)
	}
	if n := count(t, dbPath, false); n != 1 {
		t.Errorf("got %d rows, want 1", n)
	}
}

// 前回の初期化が途中で失敗し、空のファイルだけが残った状態から復旧できる
func TestInitializeRecoversEmptyFile(t *testing.T) {
	dbPath := filepath.Join(t.TempDir(), "data.db")
	if err := os.WriteFile(dbPath, nil, 0o644); err != nil {
		t.Fatal(err)
	}
	if err := Initialize(dbPath); err != nil {
		t.Fatal(err)
	}
	if n := count(t, dbPath, false); n != 0 {
		t.Errorf("got %d rows, want 0", n)
	}
}

func TestInitializeReportsFailure(t *testing.T) {
	file := filepath.Join(t.TempDir(), "file")
	if err := os.WriteFile(file, nil, 0o644); err != nil {
		t.Fatal(err)
	}
	if err := Initialize(filepath.Join(file, "data.db")); err == nil {
		t.Error("Initialize succeeded, want an error")
	}
}
