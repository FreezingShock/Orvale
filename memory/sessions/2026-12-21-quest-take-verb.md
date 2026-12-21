# `quest take <name>` script verb + quest_crops.input (21 Dec)
Made: script verb `quest take <name>` (a Garden villager's errand, no talk box); docs/workflow/input-scripts/quest_crops.input enters the Garden, takes Hallie's and Wenna's errands, waits 60 s and shoots both homestead plots.
Verified: cargo check; plot coordinates from grower_homestead.rs. Not verified: the script run end to end (headless runs reach the Garden too slowly), poses from snaps only.
Next: PC run of the script.
