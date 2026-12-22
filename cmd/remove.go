package cmd

import (
	"bufio"
	"errors"
	"fmt"
	"io"
	"strings"

	"github.com/logrusorgru/aurora/v4"
	"github.com/spf13/cobra"
)

var removeCmd = &cobra.Command{
	Use:     "remove",
	Short:   "Removes the selected directory from the list of bookmark",
	Long:    ``,
	PreRunE: preRunPeco,
	RunE:    runRemove,
}

func init() {
	rootCmd.AddCommand(removeCmd)
}

func runRemove(cmd *cobra.Command, args []string) error {
	repo, err := openDirectoryRepository()
	if err != nil {
		return err
	}

	dir, err := chooseDirFromAllDirs(repo)
	if err != nil {
		return err
	}

	if dir == nil {
		return nil
	}

	fmt.Println("path: " + dir.Path)
	fmt.Println()

	fmt.Printf("Do you want to delete it? (y/n): ")

	yn, err := bufio.NewReader(cmd.InOrStdin()).ReadString('\n')
	if err != nil && !errors.Is(err, io.EOF) {
		return err
	}

	fmt.Println()

	if strings.EqualFold(strings.TrimSpace(yn), "y") {
		err := repo.Remove(dir)
		if err != nil {
			return err
		}

		fmt.Println(aurora.Yellow("remove from database"))
	}

	return nil
}
