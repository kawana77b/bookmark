package repository

import (
	"errors"
	"path/filepath"
	"testing"

	"github.com/kawana77b/bookmark/internal/database"
	"github.com/kawana77b/bookmark/internal/models"
)

func newTestRepository(t *testing.T) *DirectoryRepository {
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

	return NewDirectoryRepository(db)
}

func add(t *testing.T, repo *DirectoryRepository, paths ...string) {
	t.Helper()
	for _, p := range paths {
		if err := repo.Add(models.NewDirectory(p)); err != nil {
			t.Fatal(err)
		}
	}
}

func TestFindAllSortsByPathLength(t *testing.T) {
	repo := newTestRepository(t)
	add(t, repo, "/long/path", "/b", "/a")

	dirs, err := repo.FindAll()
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
	repo := newTestRepository(t)
	add(t, repo, "/a")

	if d, err := repo.FindByPath("/a"); err != nil || d.Path != "/a" {
		t.Errorf("FindByPath(/a) = %v, %v", d, err)
	}

	var notFound DirectoryNotFoundError
	if _, err := repo.FindByPath("/b"); !errors.As(err, &notFound) {
		t.Errorf("FindByPath(/b) error = %v, want DirectoryNotFoundError", err)
	}
}

func TestRemove(t *testing.T) {
	repo := newTestRepository(t)
	add(t, repo, "/a", "/b", "/c")

	dirs, err := repo.FindAll()
	if err != nil {
		t.Fatal(err)
	}
	if err := repo.Remove(dirs[0]); err != nil {
		t.Fatal(err)
	}
	if err := repo.RemoveRange(dirs[1:2]); err != nil {
		t.Fatal(err)
	}

	rest, err := repo.FindAll()
	if err != nil {
		t.Fatal(err)
	}
	if len(rest) != 1 || rest[0].Path != "/c" {
		t.Errorf("remaining = %v, want only /c", rest)
	}
}

// 1件でも失敗したら、それまでの削除も取り消される
func TestRemoveRangeRollsBack(t *testing.T) {
	repo := newTestRepository(t)
	add(t, repo, "/a")
	dirs, err := repo.FindAll()
	if err != nil {
		t.Fatal(err)
	}

	// 主キーのない削除はgormがエラーにする
	if err := repo.RemoveRange(append(dirs, &models.Directory{})); err == nil {
		t.Fatal("RemoveRange succeeded, want an error")
	}
	if _, err := repo.FindByPath("/a"); err != nil {
		t.Errorf("/a was not restored: %v", err)
	}
}

// データベースのエラーを握りつぶさず、「見つからない」とも混同しない
func TestDatabaseErrorsAreReturned(t *testing.T) {
	repo := newTestRepository(t)
	add(t, repo, "/a")
	d, err := repo.FindByPath("/a")
	if err != nil {
		t.Fatal(err)
	}
	if err := repo.db.Migrator().DropTable(&models.Directory{}); err != nil {
		t.Fatal(err)
	}

	if _, err := repo.FindAll(); err == nil {
		t.Error("FindAll returned no error")
	}
	var notFound DirectoryNotFoundError
	if _, err := repo.FindByPath("/a"); err == nil || errors.As(err, &notFound) {
		t.Errorf("FindByPath error = %v, want a database error", err)
	}
	if err := repo.Add(models.NewDirectory("/b")); err == nil {
		t.Error("Add returned no error")
	}
	if err := repo.Remove(d); err == nil {
		t.Error("Remove returned no error")
	}
	if err := repo.RemoveRange([]*models.Directory{d}); err == nil {
		t.Error("RemoveRange returned no error")
	}
}
