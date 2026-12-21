-- Load explicitly in the saved starter's buffer in a trusted project.
local buffer = vim.api.nvim_get_current_buf()
local namespace = vim.api.nvim_create_namespace("wesley.toml")
local function check()
  local path = vim.api.nvim_buf_get_name(buffer)
  local schema, matches = path:gsub("%.template%.toml$", ".toml.schema.json")
  assert(matches == 1, "Open a NAME.template.toml starter")
  assert(not vim.bo[buffer].modified, "Save changes before checking")
  local xtask = assert(vim.env.WESLEY_XTASK, "Set WESLEY_XTASK to the trusted xtask executable")
  local result = vim.system({ xtask, "toml-check", schema, path }, { text = true }):wait()
  local diagnostics = {}
  if result.code ~= 0 then
    diagnostics[1] = {
      lnum = 0,
      col = 0,
      severity = vim.diagnostic.severity.ERROR,
      source = "Wesley",
      message = vim.trim(result.stderr),
    }
  end
  vim.diagnostic.set(namespace, buffer, diagnostics)
end
vim.api.nvim_buf_create_user_command(buffer, "CheckWesleyToml", check, {})
