package cmd

import (
	"fmt"

	"github.com/kawana77b/bookmark/internal/config"
	"github.com/spf13/cobra"
)

var getCmd = &cobra.Command{
	Use:     "get",
	Short:   "Find bookmarked directories",
	Long:    ``,
	PreRunE: preRunPeco,
	RunE:    runGet,
}

func init() {
	rootCmd.AddCommand(getCmd)
}

func runGet(cmd *cobra.Command, args []string) error {
	repo, err := openDirectoryRepository()
	if err != nil {
		return err
	}

	dir, err := chooseDirFromAllDirs(repo)
	if err != nil {
		return err
	}

	// 選択されなかった場合は空行を出力する
	if dir == nil {
		fmt.Println()
		return nil
	}

	if !dir.Exists() {
		return fmt.Errorf("directory is not available: %s. run '%s refresh' to remove missing directories", dir.Path, config.APP_NAME)
	}

	fmt.Println(dir.Path)

	return nil
}
