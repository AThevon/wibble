# Music

Module id `music` (`src/modules/music/`).

## What it reacts to

When Music or Spotify plays, the wibble dances (the `Dance` stance,
`dance_loop` time-warped to the tempo), every kind. The music wakes it
from a nap, and while it plays the wibble does not nap and dances most of
the time, with a short walk or a toy now and then (docs/creature.md,
"Dance"). Once the music has been paused or stopped for about 8 seconds,
or the player quits, the dance ends; a shorter pause, or skipping a track,
does not stop it. Asleep because you are away, it sleeps on through the
music and dances once you are back.

## What it reads

Wibble only listens. Music and Spotify post a notice to every app each
time they play, pause, stop or change track (`com.apple.Music.playerInfo`
and `com.spotify.client.PlaybackStateChanged`, with the player's state),
and macOS tells every app when another one quits. No permission is asked,
nothing is polled, no player is launched or woken. The notices are heard
as they come, also while Wibble is not the active app (AppKit would
otherwise hold them until Wibble is active again).

The one limit: music that was already playing when Wibble started is seen
at its next pause, play or track change, since the players say nothing in
between. Music in a browser (a web player, a video site) is not seen.

## The tempo

By default the jelly dances at 120 beats per minute. Music knows the tempo
of many songs (the beats per minute in a song's info), but only tells it
when asked through AppleScript, which macOS treats as Wibble controlling
Music and asks you about once. So Wibble asks only if you turn on **Ask
Music the tempo**: then one short question to Music per new song, never
between songs. The tempo is folded into 70 to 180 beats per minute.
Spotify does not tell the tempo: its music always dances at 120.

If you refuse the macOS prompt, Wibble stops asking and the Settings page
says so; allow it later in System Settings › Privacy & Security ›
Automation › Wibble, then turn the setting off and on.

## Settings

Settings › Wibble › Reactions and calm › Music:

- **Dance to the music** (on by default), the section's main switch.
  Turning it off mid-song ends the dance and stops listening. Its bubble
  on that page is a note (`Bubble::Dance`).

Settings › Services › Music (its tile says its permission, Automation):

- **Ask Music the tempo** (off by default, while it dances): asks Music
  each new song's tempo, as above.
- A link to its dance on Reactions and calm.

Settings › Privacy › Permissions › Asking Music says whether macOS lets
Wibble ask, with a link to its service.

## Permission

Automation of Music (Apple events), asked by macOS the first time Wibble
asks Music a tempo, and only while **Ask Music the tempo** is on. Nothing
else.
