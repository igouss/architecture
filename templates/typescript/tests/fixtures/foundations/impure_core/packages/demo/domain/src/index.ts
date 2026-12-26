import fs from "node:fs"
export const bad = () => fs.existsSync(".")
