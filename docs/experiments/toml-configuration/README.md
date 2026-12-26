# TOML configuration checks

Build TomlConfigurationChecks.rvnproj with the development bundle. Pass its usual
neoCLR interpreter or JIT command to `python3 verify.py`, using absolute paths
for the executable, assembly and libraries. The driver runs it in a temporary
directory with base TOML, environment-specific TOML and JSON files and a process
environment override. It checks explicit JSON registration, typed failures and
atomic replacement after a bad reload.

Validated on the macOS ARM64 interpreter and JIT. The two TOML settings files
in samples/web also decoded to the same keys and values as their JSON predecessors.
