package proc

import (
	"bytes"
	"errors"
	"fmt"
	"os/exec"
	"strings"
)

const (
	CMD_PECO = "peco"
)

// pecoが使えるかを調べ、使えなければerrorを返します
func CheckCanUsePeco() error {
	if _, err := exec.LookPath(CMD_PECO); err != nil {
		return fmt.Errorf("peco is required: %w", err)
	}

	return nil
}

// pecoをbufを入力に実行し、選択された行を返します。
// 選択がキャンセルされた場合は空文字を返します
func ExecPeco(buf []byte) (string, error) {
	cmd := exec.Command(CMD_PECO)
	cmd.Stdin = bytes.NewReader(buf)

	out, err := cmd.Output()
	if err != nil {
		// pecoはキャンセル時、何も出力せずに0以外で終了します
		var exitErr *exec.ExitError
		if errors.As(err, &exitErr) {
			msg := strings.TrimSpace(string(exitErr.Stderr))
			if msg == "" {
				return "", nil
			}
			return "", fmt.Errorf("peco failed: %s", msg)
		}
		return "", fmt.Errorf("failed to run peco: %w", err)
	}

	return strings.TrimRight(string(out), "\r\n"), nil
}
