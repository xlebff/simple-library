# Idea

A small TUI program helps to track a reading progress.

***
## MVP

A programm scans 'books' dir for books files, writes it into db.
Opens zathura (in bg) to read it.
Requests a new persentage value.

***
## v1

Shows some dias (progress by days & read pages (in total),
a time period reading progress, etc).

***
## v2

### v2.1

Allows to configurate folders in TOML and searching for books recursively.

### v2.2

Tracking the series and authors, adds corresponding dias.

***
## v3

Adds an auto sync with zathura.

***
## Prospective plans

Books queries, plans and terms.
Pomodoro timer as an additional module.
YAmusic & Local storage music integration as an additional module.

***
# User flow

## For MVP

Start
  |
List of books in last-opened order with persentages
Navigation by JK or arrows
  |
Pressing ENTER
A button to open the file in Zathura
A button to go back
Cute ASCI animation and prompt for new progress position
  |
 End

q / ctrl+c - escape / go back

***
# Architecture & stack

Rust with ratatui, rusqlite
SQLite as a books storage
TOML (prospectively) for configs

***
# Model

## For MVP

book {
    id;
    path;
    title;
    progress;
    last_opened;
}

***
