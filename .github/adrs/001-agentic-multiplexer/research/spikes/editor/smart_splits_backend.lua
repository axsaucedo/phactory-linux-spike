-- How smart-splits.nvim v3 calls a multiplexer backend, with a fake "phactory" backend.
-- Run: SS=<path to smart-splits.nvim clone> nvim --headless -u NONE -i NONE -l smart_splits_backend.lua
-- The backend stands in for `ph focus <dir>`: it records each call and reports whether it moved.
vim.opt.rtp:prepend(os.getenv('SS'))
local calls = {}
local fake_ph = {
  name = 'phactory', protocol_version = '3.0.0',
  detect = function() return true end,           -- real one: vim.env.PHACTORY_PANE ~= nil, no subprocess
  move = function(dir, opts)
    table.insert(calls, ('move(%s, at_edge=%s)'):format(dir, tostring(opts and opts.at_edge)))
    return dir == 'right'                         -- pretend phactory has a pane to the right only
  end,
  resize = function(dir, opts) table.insert(calls, ('resize(%s, %s)'):format(dir, opts.amount)) return true end,
}
require('smart-splits').setup({ mux = { backend = fake_ph }, at_edge = 'stop' })
vim.cmd('vsplit')                      -- two Neovim windows side by side, cursor in the left one
local ss = require('smart-splits')
local function step(label, fn)
  local before = #calls
  fn()
  local new = {}
  for i = before + 1, #calls do new[#new + 1] = calls[i] end
  print(('%-46s backend calls: %s'):format(label, #new > 0 and table.concat(new, ', ') or 'none'))
end
step('C-l from the left window (Neovim has one)', ss.move_cursor_right)
step('C-l from the right window (edge reached)', ss.move_cursor_right)
step('C-h from the right window', ss.move_cursor_left)
step('C-h from the left window (edge reached)', ss.move_cursor_left)
step('M-l resize, window does not fill the axis', ss.resize_right)
vim.cmd('only')
step('M-l resize, window fills the axis', ss.resize_right)
