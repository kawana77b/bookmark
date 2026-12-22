package cmd

import (
	"errors"
	"fmt"
	"strings"

	"github.com/kawana77b/bookmark/internal/config"
	"github.com/kawana77b/bookmark/internal/database"
	"github.com/kawana77b/bookmark/internal/models"
	"github.com/kawana77b/bookmark/internal/proc"
	"github.com/kawana77b/bookmark/internal/repository"
	"github.com/kawana77b/bookmark/internal/util"

	"github.com/spf13/cobra"
)

// pecoを使うコマンドの事前チェック
func preRunPeco(cmd *cobra.Command, args []string) error {
	return proc.CheckCanUsePeco()
}

// 初期化済みのデータベースに接続し、リポジトリを返す
func openDirectoryRepository() (*repository.DirectoryRepository, error) {
	dbPath, err := config.DbPath()
	if err != nil {
		return nil, err
	}

	if !util.FileExists(dbPath) {
		return nil, fmt.Errorf("database file does not exist. run '%s init <shell>' first", config.APP_NAME)
	}

	db, err := database.Open(dbPath)
	if err != nil {
		return nil, err
	}

	return repository.NewDirectoryRepository(db), nil
}

// 全てのディレクトリをデータベースから取得し、選択された1つを返す。選択されなければnilを返す
func chooseDirFromAllDirs(repo *repository.DirectoryRepository) (*models.Directory, error) {
	dirs, err := repo.FindAll()
	if err != nil {
		return nil, err
	}

	if len(dirs) == 0 {
		return nil, errors.New("bookmark is empty")
	}

	paths := make([]string, 0, len(dirs))
	for _, v := range dirs {
		paths = append(paths, v.Path)
	}

	res, err := proc.ExecPeco([]byte(strings.Join(paths, "\n")))
	if err != nil {
		return nil, err
	}

	for _, v := range dirs {
		if res == v.Path {
			return v, nil
		}
	}

	return nil, nil
}
