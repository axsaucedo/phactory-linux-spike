-- What `view` shows a file in: Neovim with no config but this, read-only. Markdown is
-- rendered by render-markdown.nvim, which wraps inside the cells of a table and leaves
-- the buffer as the file is, so a line here is a line of the file.
local env = vim.env
local o = vim.opt
o.termguicolors, o.swapfile, o.shadafile, o.modifiable = true, false, "NONE", false
o.laststatus, o.showmode, o.ruler, o.ignorecase, o.smartcase = 0, false, false, true, true
o.wrap, o.linebreak, o.scrolloff, o.mouse, o.clipboard = true, true, 3, "a", "unnamedplus"
vim.g.clipboard = "osc52" -- a copy goes to the Mac's clipboard through ph, as in any pane

-- Parsers from where Neovim keeps them, and a colour scheme from the file in VIEW_COLORS, if there are any. Only read.
local config, data = vim.fn.stdpath("config"), vim.fn.stdpath("data")
for _, d in ipairs({ data .. "/lazy/nvim-treesitter/runtime", data .. "/site", env.VIEW_RENDER }) do o.rtp:prepend(d) end
package.path = package.path .. ";" .. config .. "/lua/?.lua"
if not (env.VIEW_COLORS and pcall(dofile, env.VIEW_COLORS)) then vim.cmd.colorscheme("habamax") end
vim.api.nvim_set_hl(0, "Normal", { fg = "#e4e4ea" })
vim.api.nvim_set_hl(0, "CursorLine", { bg = "#1a1a26" })
-- The gutter is neon, and ph dims a line with neon in it when the pane is not in front.
for g, c in pairs({ LineNr = "#6b6480", CursorLineNr = "#b070ff", SignColumn = "#6b6480" }) do vim.api.nvim_set_hl(0, g, { fg = c }) end
o.cursorline = true -- a wrapped row of a table is shown as its source while the cursor is on it

local function heads(hl) for i, c in ipairs({ "#b070ff", "#00b0ff", "#ff5e87", "#a880ff", "#a880ff", "#a880ff" }) do
  vim.api.nvim_set_hl(0, "RenderMarkdownH" .. i, { fg = c, bold = true })
  vim.api.nvim_set_hl(0, "RenderMarkdownH" .. i .. "Bg", { bg = hl })
  vim.api.nvim_set_hl(0, "@markup.heading." .. i .. ".markdown", { fg = c, bold = true })
end end
heads("#17102a")
o.cursorcolumn = false
for g, c in pairs({ RenderMarkdownLink = { fg = "#00b0ff" }, ["@markup.link.label"] = { fg = "#00b0ff" }, RenderMarkdownCode = { bg = "#14141a" }, RenderMarkdownCodeInline = { fg = "#ffb86c", bg = "#1c1c24" }, RenderMarkdownTableHead = { fg = "#5a4a86" }, RenderMarkdownTableRow = { fg = "#5a4a86" }, ["@markup.strong"] = { fg = "#ffffff", bold = true } }) do vim.api.nvim_set_hl(0, g, c) end
pcall(function() require("render-markdown").setup({
  anti_conceal = { enabled = false }, sign = { enabled = false }, heading = { icons = { "", "", "", "" }, position = "inline" },
  pipe_table = { cell = "trimmed" }, win_options = { conceallevel = { rendered = 3 }, concealcursor = { rendered = "nvic" } }, -- the cursor's line too
}) end)

local ft = vim.bo.filetype
vim.api.nvim_create_autocmd("FileType", { callback = function(e)
  ft = e.match
  pcall(vim.treesitter.start)
  vim.wo.number = ft ~= "markdown" and ft ~= "diff"
  vim.wo.wrap = ft == "markdown" or ft == "diff"
end })

-- ---- notes ----
-- `c` on a line, or on lines selected with V, asks for a note and adds it to the file
-- that the agent who opened this reads: "path:line: note", with the line quoted.
local ns, shown = vim.api.nvim_create_namespace("notes"), env.VIEW_FILE
local function note()
  local a, b = vim.fn.line("v"), vim.fn.line(".")
  if a > b then a, b = b, a end
  vim.api.nvim_feedkeys(vim.keycode("<Esc>"), "nx", false)
  local at = a == b and a or a .. "-" .. b
  vim.ui.input({ prompt = " note on line " .. at .. ": " }, function(text)
    if not text or text == "" then return end
    local quote = vim.api.nvim_buf_get_lines(0, a - 1, a, false)[1]
    local f = assert(io.open(env.VIEW_NOTES, "a"))
    f:write(shown, ":", at, ": ", text, "\n    > ", vim.trim(quote):sub(1, 160), "\n"); f:close()
    vim.api.nvim_buf_set_extmark(0, ns, b - 1, 0, { virt_lines = { { { "  ┃ " .. text, "DiagnosticWarn" } } } })
  end)
end

-- ---- keys ----
local function map(k, f, m) vim.keymap.set(m or "n", k, f, { nowait = true, silent = true }) end
map("q", "<cmd>qa!<cr>")
map("<Esc>", function() if vim.v.hlsearch == 1 then vim.cmd.nohlsearch() else vim.cmd("qa!") end end)
map("c", note, { "n", "x" })
map("<Space>", "<C-d>"); map("b", "<C-u>")
local head = function(back) return function() vim.fn.search(ft == "diff" and "^diff --git\\|^@@" or "^#\\+ ", back and "bW" or "W"); vim.cmd("normal! zt") end end
map("]", head(false)); map("[", head(true))
-- Enter follows a link: to a heading of this file, or to another file.
map("<CR>", function()
  local line, col, s = vim.api.nvim_get_current_line(), vim.fn.col("."), 1
  while true do
    local i, j, to = line:find("%[[^%]]*%]%(([^)]+)%)", s)
    if not i then break end
    if col >= i and col <= j then
      local file, anchor = to:match("^([^#]*)#?(.*)$")
      if to:match("^%a+://") then return vim.ui.open(to) end
      if file ~= "" then vim.cmd.edit(vim.fn.fnamemodify(vim.fn.expand("%:p:h") .. "/" .. file, ":p")); shown = vim.fn.expand("%:.") end
      if anchor ~= "" then for n, l in ipairs(vim.api.nvim_buf_get_lines(0, 0, -1, false)) do
        local h = l:match("^#+ (.+)$")
        if h and h:lower():gsub("[^%w%- _]", ""):gsub(" ", "-") == anchor then vim.api.nvim_win_set_cursor(0, { n, 0 }); vim.cmd("normal! zt"); break end
      end end
      return
    end
    s = j + 1
  end
  pcall(vim.cmd, "normal! gf")
end)
-- The same file at the same line, right of or below the pane it was opened from.
local function out(where) return function()
  if vim.system({ env.VIEW_SELF, env.VIEW_FILE, "--line", tostring(vim.fn.line(".")), where, "--again" }):wait().code == 0 then vim.cmd("qa!") end
end end
map("s", out("--right")); map("i", out("--below"))
