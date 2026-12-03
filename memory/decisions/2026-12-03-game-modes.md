# Game modes

Status: Decided (Nathan, 3 Dec 2026)

- Survival (default), Creative, Adventure. G quick switcher. F flight in Creative only.
- Adventure cannot break or place; Creative breaks instantly. Mode state lives in App (`self.mode`, rules in
  `orvale::mode`); mode changes are events the chat shows as system lines.
