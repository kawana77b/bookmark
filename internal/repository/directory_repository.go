package repository

import (
	"cmp"
	"slices"

	"github.com/kawana77b/bookmark/internal/models"
	"gorm.io/gorm"
)

/*----------------------------
* error
*----------------------------*/

type DirectoryNotFoundError struct {
	Path string
}

func (e DirectoryNotFoundError) Error() string {
	return "directory is not found: " + e.Path
}

/*----------------------------
* repository
*----------------------------*/

type DirectoryRepository struct {
	db *gorm.DB
}

func NewDirectoryRepository(db *gorm.DB) *DirectoryRepository {
	return &DirectoryRepository{db: db}
}

// 全てのディレクトリを、パスの短い順に返します
func (r *DirectoryRepository) FindAll() ([]*models.Directory, error) {
	var dirs []*models.Directory
	if err := r.db.Order("id").Find(&dirs).Error; err != nil {
		return nil, err
	}

	slices.SortStableFunc(dirs, func(a, b *models.Directory) int {
		return cmp.Compare(len(a.Path), len(b.Path))
	})

	return dirs, nil
}

// パスが一致するディレクトリを返します。なければDirectoryNotFoundErrorを返します
func (r *DirectoryRepository) FindByPath(path string) (*models.Directory, error) {
	dir := &models.Directory{}
	tx := r.db.Limit(1).Find(dir, "path = ?", path)
	if tx.Error != nil {
		return nil, tx.Error
	}
	if tx.RowsAffected == 0 {
		return nil, DirectoryNotFoundError{Path: path}
	}

	return dir, nil
}

func (r *DirectoryRepository) Add(dir *models.Directory) error {
	return r.db.Create(dir).Error
}

func (r *DirectoryRepository) Remove(dir *models.Directory) error {
	return r.db.Delete(dir).Error
}

// 全てのディレクトリを削除します。1つでも失敗した場合は全て取り消します
func (r *DirectoryRepository) RemoveRange(dirs []*models.Directory) error {
	return r.db.Transaction(func(tx *gorm.DB) error {
		for _, v := range dirs {
			if err := tx.Delete(v).Error; err != nil {
				return err
			}
		}
		return nil
	})
}
