local M = {}

local options = {
	-- no background of its own: the terminal's (translucent) one shows through
	transparent = false,
}

---@param opts? { transparent?: boolean }
function M.setup(opts)
	options = vim.tbl_extend("force", options, opts or {})
end

-- what :colorscheme bavella runs
function M.load()
	-- clearing costs time at startup, and there is nothing to clear before the first colorscheme
	if vim.g.colors_name then
		vim.cmd.highlight("clear")
	end
	vim.g.colors_name = "bavella"

	local palette = require("bavella.palette")
	for name, settings in pairs(require("bavella.groups")(palette, options)) do
		vim.api.nvim_set_hl(0, name, settings)
	end
	for i, color in ipairs(palette.ansi) do
		vim.g["terminal_color_" .. (i - 1)] = color
	end
end

return M
