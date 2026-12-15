-- Transport drift gate: the two transport copies stay identical apart from the
-- crate rename. `crates/airsdk-claude/src/transport/` is the reference copy and
-- `crates/airsdk-openrouter/src/transport/` the moved copy (ADR 0001 term 2:
-- one transport copy per crate, kept in lockstep). Each pair of same-named files
-- is compared after replacing exactly the two crate-name spellings with one
-- placeholder — the path form (`airsdk_claude` / `airsdk_openrouter`) and the
-- package form (`airsdk-claude` / `airsdk-openrouter`) — so only that rename is
-- tolerated. No broader masking: anything else that differs is drift and fails
-- this check. A file present in only one copy is drift too, including
-- unexpected new files.
--
--   airsl run --policy confined --allow-read . scripts/check-transport-drift.lua
--
-- with the workspace root as the working directory.

local fs = airsstack.fs

local claude_dir = "crates/airsdk-claude/src/transport"
local openrouter_dir = "crates/airsdk-openrouter/src/transport"

-- Top-level *.rs only, as the shell glob `dir/*.rs` matched: no recursion.
local function rs_files(dir)
  local out = {}
  for _, rel in ipairs(fs.walk(dir, "*.rs")) do
    if not rel:find("/", 1, true) then
      out[#out + 1] = rel
    end
  end
  table.sort(out)
  return out
end

-- Quote every non-alphanumeric so the spelling reads literally (`-` is magic
-- in Lua patterns; `_` is not, but quoting it is harmless).
local function literal(pattern)
  return (pattern:gsub("(%W)", "%%%1"))
end

-- Same two replacements on each side, path form first like the sed pair: each
-- spelling maps to one shared placeholder, so the rename cancels out and only
-- real differences remain.
local function normalize(text, path_form, package_form)
  local out = text:gsub(literal(path_form), "AIRSDK_CRATE")
  out = out:gsub(literal(package_form), "AIRSDK-CRATE")
  return out
end

local function lines_of(text)
  local lines = {}
  for line in (text .. "\n"):gmatch("(.-)\r?\n") do
    lines[#lines + 1] = line
  end
  if text:sub(-1) == "\n" then
    lines[#lines] = nil
  end
  return lines
end

local function first_diff(left, right)
  local a, b = lines_of(left), lines_of(right)
  for i = 1, math.max(#a, #b) do
    if a[i] ~= b[i] then
      return i, a[i], b[i]
    end
  end
  return nil
end

local failures = 0

local claude_files = rs_files(claude_dir)
local openrouter_files = rs_files(openrouter_dir)

local claude_set, openrouter_set = {}, {}
for _, name in ipairs(claude_files) do
  claude_set[name] = true
end
for _, name in ipairs(openrouter_files) do
  openrouter_set[name] = true
end

for _, name in ipairs(claude_files) do
  if not openrouter_set[name] then
    print("drift: " .. name .. " exists in only one transport copy")
    failures = failures + 1
  end
end
for _, name in ipairs(openrouter_files) do
  if not claude_set[name] then
    print("drift: " .. name .. " exists in only one transport copy")
    failures = failures + 1
  end
end

for _, name in ipairs(claude_files) do
  if openrouter_set[name] then
    local left = normalize(fs.read(claude_dir .. "/" .. name), "airsdk_claude", "airsdk-claude")
    local right =
      normalize(fs.read(openrouter_dir .. "/" .. name), "airsdk_openrouter", "airsdk-openrouter")
    if left ~= right then
      print("drift: transport/" .. name .. " differs beyond the crate-name rename")
      local at, a, b = first_diff(left, right)
      print("  first difference at line " .. at .. ":")
      print("  < " .. (a or "(no line)"))
      print("  > " .. (b or "(no line)"))
      failures = failures + 1
    end
  end
end

if failures > 0 then
  error("transport drift check failed: " .. failures .. " file(s) differ")
end
print("transport copies are in sync")
