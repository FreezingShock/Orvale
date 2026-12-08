# Feel toggles: smooth mouse look off, head bob on

Status: Decided (8 Dec 2026, coordinator call on Nate's feel audit)

Smooth mouse look defaults off, so raw input stays the default. Head bob and the landing dip share one Options toggle, "Head bob and landing dip", defaulting on at a subtle amount, with an off switch. Settings `smooth_look` and `head_bob` in `orvale_core/src/settings.rs`. Source: PRs #631 and the audit docs/audits/AUDIT_2026-12-08-feel.md.
