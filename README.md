# nushell-hist-thing

A simple interactive history search for Nushell.

## Why?

I wanted something that feels more like Bash/Zsh's `Ctrl+R`.

With Nushell's built in history search you press Enter to select a command, then Enter again to run it. This just executes the selected command as soon as you press Enter.

It only works with Nushell's SQLite history and takes advantage of history isolation, so you only search commands from the current session. It's nice for restarting dev servers or rerunning commands you just used, while keeping something like Atuin around for searching your full history.

## Installation

Build it with Cargo:

```sh
cargo build --release
```

Then put the binary somewhere in your `$PATH` or use the full path in your Nushell config.

## CLI

```text
Usage: nushell_hist_thing [OPTIONS] --db <DB> --session <SESSION>

Options:
      --db <DB>
      --session <SESSION>
      --forward-format <FORWARD_FORMAT>    [default: (forward-i-search)]
      --backward-format <BACKWARD_FORMAT>  [default: (reverse-i-search)]
  -h, --help                               Print help
```

## Nushell setup

Enable SQLite history and session isolation:

```nushell
$env.config.history = {
    max_size: 100_000
    sync_on_enter: true
    file_format: "sqlite"
    isolation: true
}
```

Add a helper function:

```nushell
def _hist_search [] {
    let res = (
        ^/path/to/nushell_hist_thing
            --db /path/to/history.sqlite3
            --session (history session)
            --forward-format "am i a good girl? >w<"
            --backward-format "i am a bottom >w<"
        e>| str trim
    )

    if ($res | str starts-with "__execute__:") {
        commandline edit --accept ($res | str replace "__execute__:" "")
    } else if ($res | is-not-empty) {
        commandline edit $res
    }
}
```

Finally, bind it to `Ctrl+R`:

```nushell
$env.config.keybindings = ($env.config.keybindings | append [
    {
        name: history_search
        modifier: control
        keycode: char_r
        mode: [emacs, vi_normal, vi_insert]
        event: { send: executehostcommand cmd: "_hist_search" }
    }
])
```

That's it. Press `Ctrl+R`, search through commands from the current session, and pressing Enter runs the selected command immediately.
