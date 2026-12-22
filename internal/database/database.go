package database

import (
	"fmt"
	"os"
	"path/filepath"

	"github.com/kawana77b/bookmark/internal/models"

	"gorm.io/driver/sqlite"
	"gorm.io/gorm"
	"gorm.io/gorm/logger"
)

// データベースと接続し、gorm.DBのポインタを取得します
func Open(dbPath string) (*gorm.DB, error) {
	return gorm.Open(sqlite.Open(dbPath), &gorm.Config{
		CreateBatchSize: 100,
		// gormの既定のロガーは標準出力に書き込み、シェルが読み取るコマンドの出力を壊すため無効にします。
		// エラーは戻り値で扱います
		Logger: logger.Discard,
	})
}

// データベースを初期化します。初期化済みの場合は何も変更しません
func Initialize(dbPath string) error {
	if err := os.MkdirAll(filepath.Dir(dbPath), 0o755); err != nil {
		return fmt.Errorf("failed to create the database directory: %w", err)
	}

	db, err := Open(dbPath)
	if err != nil {
		return fmt.Errorf("failed to open the database: %w", err)
	}
	if sqlDB, err := db.DB(); err == nil {
		defer sqlDB.Close()
	}

	if db.Migrator().HasTable(&models.Directory{}) {
		return nil
	}
	if err := db.AutoMigrate(&models.Directory{}); err != nil {
		return fmt.Errorf("failed to create the database tables: %w", err)
	}

	return nil
}
