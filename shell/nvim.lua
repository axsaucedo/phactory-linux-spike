-- Written by `ph setup --neovim`. `ph setup --undo neovim` deletes this file.
-- In a phactory pane, C-h/j/k/l leave Neovim at its edge into the next pane. It is in after/plugin so that it
-- wins over vim-tmux-navigator's own keys, which only do that inside tmux. Outside ph nothing changes.
if vim.env.PH_PANE then
  for key, dir in pairs({ h = 'left', j = 'down', k = 'up', l = 'right' }) do
    vim.keymap.set('n', '<C-' .. key .. '>', function()
      local win = vim.fn.winnr()
      vim.cmd('wincmd ' .. key)
      if vim.fn.winnr() == win then vim.fn.system({ 'ph', 'move', dir }) end
    end)
  end
end
