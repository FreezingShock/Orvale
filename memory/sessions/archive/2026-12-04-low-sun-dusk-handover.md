# Low morning and evening sun, smooth sun-to-moon hand-over (4 Dec 2026)

Agreed with the lighting thread: the sky owns the clock and the sun curve; lighting owns light_color,
ambient_sky and sky_fog.

- `terrane_core::sky::sun_dir` bends the sun's height toward the horizon away from noon:
  `y' = noon * (y / noon)^2` (LOW_SUN_POWER). In summer that puts 7:00 at about 0.15 and 8:30 at about 0.40
  (was 0.37 and 0.61), mirrored in the evening. Sunrise, sunset and noon are unchanged.
- The light hands over from sun to moon where they are equally strong, with strength = their difference, so
  the ~160 degree swing in direction happens at zero direct light. Test walks 16 days minute by minute.
- sky_golden / sky_rays preset moved to 15:24, since the old 16:54 sun is now nearly down.

Verified: core and app unit tests; headless captures at 7:00, 8:30 and sky_golden
(project files sky-v2/low-sun/low_sun.png). Not seen on the PC GPU.
