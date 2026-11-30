# Row menu items and action outcomes (Step 18k, ADR-081). Loaded with the action code on first
# use, so the main window's first load does not carry them.

# $name is the session's or project's name.
action-menu-of = Actions for { $name }
action-open = Open
action-list-sessions = List its sessions
action-started-terminal = Opening a terminal.
action-started-resume = Resuming the session in a terminal.
action-started-folder = Opening the folder.
action-refused-unknown = This item is no longer in the database.
action-refused-invalid-id = The session ID has unexpected characters, so it is not passed to a command.
action-refused-folder-missing = The folder no longer exists or was never recorded.
action-refused-claude-not-found = claude was not found on PATH.
action-copy-command = Copy the command
# $error is the system's message.
action-failed = Could not start: { $error }
