package controllers

import (
	"errors"
	"path/filepath"
	"testing"

	"github.com/kawana77b/bookmark/internal/database"
	"github.com/kawana77b/bookmark/internal/models"
)

func newTestController(t *testing.T) *DirectoryController {
	t.Helper()

	dbPath := filepath.Join(t.TempDir(), "data.db")
	if err := database.Initialize(dbPath); err != nil {
		t.Fatal(err)
	}
	db, err := database.Open(dbPath)
	if err != nil {
		t.Fatal(err)
	}
	sqlDB, err := db.DB()
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { sqlDB.Close() })

	return NewDirectoryController(db)
}

func add(t *testing.T, c *DirectoryController, paths ...string) {
	t.Helper()
	for _, p := range paths {
		if err := c.Add(models.NewDirectory(p)); err != nil {
			t.Fatal(err)
		}
	}
}

func TestFindAllSortsByPathLength(t *testing.T) {
	c := newTestController(t)
	add(t, c, "/long/path", "/b", "/a")

	dirs, err := c.FindAll()
	if err != nil {
		t.Fatal(err)
	}

	want := []string{"/b", "/a", "/long/path"}
	if len(dirs) != len(want) {
		t.Fatalf("got %d directories, want %d", len(dirs), len(want))
	}
	for i, d := range dirs {
		if d.Path != want[i] {
			t.Errorf("dirs[%d] = %q, want %q", i, d.Path, want[i])
		}
	}
}

func TestFindByPath(t *testing.T) {
	c := newTestController(t)
	add(t, c, "/a")

	if d, err := c.FindByPath("/a"); err != nil || d.Path != "/a" {
		t.Errorf("FindByPath(/a) = %v, %v", d, err)
	}

	var notFound DirectoryNotFoundError
	if _, err := c.FindByPath("/b"); !errors.As(err, &notFound) {
		t.Errorf("FindByPath(/b) error = %v, want DirectoryNotFoundError", err)
	}
}

func TestRemove(t *testing.T) {
	c := newTestController(t)
	add(t, c, "/a", "/b", "/c")

	dirs, err := c.FindAll()
	if err != nil {
		t.Fatal(err)
	}
	if err := c.Remove(dirs[0]); err != nil {
		t.Fatal(err)
	}
	if err := c.RemoveRange(dirs[1:2]); err != nil {
		t.Fatal(err)
	}

	rest, err := c.FindAll()
	if err != nil {
		t.Fatal(err)
	}
	if len(rest) != 1 || rest[0].Path != "/c" {
		t.Errorf("remaining = %v, want only /c", rest)
	}
}

// 1件でも失敗したら、それまでの削除も取り消される
func TestRemoveRangeRollsBack(t *testing.T) {
	c := newTestController(t)
	add(t, c, "/a")
	dirs, err := c.FindAll()
	if err != nil {
		t.Fatal(err)
	}

	// 主キーのない削除はgormがエラーにする
	if err := c.RemoveRange(append(dirs, &models.Directory{})); err == nil {
		t.Fatal("RemoveRange succeeded, want an error")
	}
	if _, err := c.FindByPath("/a"); err != nil {
		t.Errorf("/a was not restored: %v", err)
	}
}

// データベースのエラーを握りつぶさず、「見つからない」とも混同しない
func TestDatabaseErrorsAreReturned(t *testing.T) {
	c := newTestController(t)
	add(t, c, "/a")
	d, err := c.FindByPath("/a")
	if err != nil {
		t.Fatal(err)
	}
	if err := c.db.Migrator().DropTable(&models.Directory{}); err != nil {
		t.Fatal(err)
	}

	if _, err := c.FindAll(); err == nil {
		t.Error("FindAll returned no error")
	}
	var notFound DirectoryNotFoundError
	if _, err := c.FindByPath("/a"); err == nil || errors.As(err, &notFound) {
		t.Errorf("FindByPath error = %v, want a database error", err)
	}
	if err := c.Add(models.NewDirectory("/b")); err == nil {
		t.Error("Add returned no error")
	}
	if err := c.Remove(d); err == nil {
		t.Error("Remove returned no error")
	}
	if err := c.RemoveRange([]*models.Directory{d}); err == nil {
		t.Error("RemoveRange returned no error")
	}
}
