# A review with an analyser

The analyser finds, and the subagent judges what it found.

1. **Find out how the project runs it,** in its instructions, its build files and its CI configuration. If the project has no analyser of that name, say so, install nothing, and stop.
2. **Get its results.** If the project's platform shows them already, as GitHub does for CodeQL, read them there with the tool the project has. Otherwise run it in `before` and in `after`, with the project's own command and settings.
3. **Keep what only `after` has,** and count the rest. If a run fails, or reads no file, that is no clean result: say what it printed.
4. **Hand those to the subagent,** each with its place, and give it this to look for:

   ```text
   An analyser reported the results above on this change. For each, find out whether it can go wrong in this project, and with which input. Look for the same fault in the rest of the change, where the analyser may have missed it.
   ```

If nothing is left to hand over, start no subagent, and say so as the result.
