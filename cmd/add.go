package cmd

import (
	"errors"
	"fmt"
	"os"

	"github.com/kawana77b/bookmark/internal/controllers"
	"github.com/kawana77b/bookmark/internal/models"

	"github.com/logrusorgru/aurora/v4"
	"github.com/spf13/cobra"
)

var addCmd = &cobra.Command{
	Use:   "add",
	Short: "Bookmark the current working directory",
	Long:  ``,
	RunE:  runAdd,
}

func init() {
	rootCmd.AddCommand(addCmd)
}

func runAdd(cmd *cobra.Command, args []string) error {
	wd, err := os.Getwd()
	if err != nil {
		return err
	}

	c, err := openDirectoryController()
	if err != nil {
		return err
	}

	var notFound controllers.DirectoryNotFoundError
	if _, err := c.FindByPath(wd); err == nil {
		return errors.New("directory is already registered")
	} else if !errors.As(err, &notFound) {
		return err
	}

	if err := c.Add(models.NewDirectory(wd)); err != nil {
		return err
	}

	fmt.Printf("bookmarked: %s\n", aurora.Yellow(wd))

	return nil
}
