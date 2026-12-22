package models

import (
	"errors"
	"io/fs"
	"os"
	"syscall"
	"time"
)

type Directory struct {
	Id        uint `gorm:"primaryKey"`
	Path      string
	CreatedAt time.Time
}

func NewDirectory(path string) *Directory {
	return &Directory{
		Path:      path,
		CreatedAt: time.Now(),
	}
}

// ディレクトリとして利用できるか調べます
func (d *Directory) Exists() bool {
	fi, err := os.Stat(d.Path)
	return err == nil && fi.IsDir()
}

// ディレクトリが確実に失われているか調べます。
// 権限不足などで状態を確認できない場合は、失われたとは見なしません
func (d *Directory) IsMissing() bool {
	fi, err := os.Stat(d.Path)
	if err != nil {
		return errors.Is(err, fs.ErrNotExist) || errors.Is(err, syscall.ENOTDIR)
	}
	return !fi.IsDir()
}
