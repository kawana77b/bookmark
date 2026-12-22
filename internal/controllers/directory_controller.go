package controllers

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
* controller
*----------------------------*/

type DirectoryController struct {
	db *gorm.DB
}

func NewDirectoryController(db *gorm.DB) *DirectoryController {
	return &DirectoryController{db: db}
}

// 全てのディレクトリを、パスの短い順に返します
func (d *DirectoryController) FindAll() ([]*models.Directory, error) {
	var dirs []*models.Directory
	if err := d.db.Order("id").Find(&dirs).Error; err != nil {
		return nil, err
	}

	slices.SortStableFunc(dirs, func(a, b *models.Directory) int {
		return cmp.Compare(len(a.Path), len(b.Path))
	})

	return dirs, nil
}

// パスが一致するディレクトリを返します。なければDirectoryNotFoundErrorを返します
func (d *DirectoryController) FindByPath(path string) (*models.Directory, error) {
	dir := &models.Directory{}
	tx := d.db.Limit(1).Find(dir, "path = ?", path)
	if tx.Error != nil {
		return nil, tx.Error
	}
	if tx.RowsAffected == 0 {
		return nil, DirectoryNotFoundError{Path: path}
	}

	return dir, nil
}

func (d *DirectoryController) Add(dir *models.Directory) error {
	return d.db.Create(dir).Error
}

func (d *DirectoryController) Remove(dir *models.Directory) error {
	return d.db.Delete(dir).Error
}

// 全てのディレクトリを削除します。1つでも失敗した場合は全て取り消します
func (d *DirectoryController) RemoveRange(dirs []*models.Directory) error {
	return d.db.Transaction(func(tx *gorm.DB) error {
		for _, v := range dirs {
			if err := tx.Delete(v).Error; err != nil {
				return err
			}
		}
		return nil
	})
}
