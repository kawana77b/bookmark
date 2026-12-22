package util

import (
	"os"
)

// ファイルが存在するか調べます。状態を取得できない場合はfalseです
func FileExists(path string) bool {
	f, err := os.Stat(path)
	return err == nil && !f.IsDir()
}
