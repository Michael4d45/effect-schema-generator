// Run after compiling the example under target/generated (see README).
const assert = require("node:assert/strict")
const { Schema } = require("effect")
const { ReportSchema } = require("../target/generated/App/Models/Report.js")

const decode = Schema.decodeUnknownSync(ReportSchema)
const project = { id: "demo", displayName: null, state: "done" }

function report(row) {
  return {
    projects: {
      current_page: 1,
      data: [row],
      first_page_url: "/",
      from: 1,
      last_page: 1,
      last_page_url: "/",
      links: [{ url: null, label: "...", active: false }],
      next_page_url: null,
      path: "/",
      per_page: 25,
      prev_page_url: null,
      to: 1,
      total: 1,
    },
    "time-series": { example: ["1.20", null] },
  }
}

for (const row of [project, { ...project, tasks: [{ id: 1, project: null }] }]) {
  assert.deepEqual(decode(report(row)), report(row))
}
for (const invalid of [{ state: "Finished" }, { notes: null }, { tasks: null }]) {
  assert.throws(() => decode(report({ ...project, ...invalid })))
}
const { displayName, ...missing } = project
assert.throws(() => decode(report(missing)))
