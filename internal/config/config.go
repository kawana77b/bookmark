package config

import (
	"fmt"
	"os"
	"path/filepath"
)

const (
	APP_NAME = "bookmark"
	DB_NAME  = "data.db"
)

// データベース配置位置の固定絶対パスを返します
func DbPath() (string, error) {
	d, err := os.UserCacheDir()
	if err != nil {
		return "", fmt.Errorf("cannot determine the database location: %w", err)
	}
	return filepath.Join(d, APP_NAME, DB_NAME), nil
}
