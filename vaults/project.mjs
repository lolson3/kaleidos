// Shared graph for projection tests and a disposable exhibition project.
export const titles = new Map([["project", "Exhibition"]]);
export const relations = [];

function add(parent, id, title) {
  titles.set(id, title);
  relations.push([parent, "contains", id]);
}

const groups = {
  components: ["Assembly", "Lighting", "Mounts"],
  resources: ["Materials", "Tools", "Storage"],
  research: ["Interviews", "Surveys", "Observations"],
  design: ["Concept", "Signage", "Print", "Typography"],
  operations: ["Access", "Transport", "Safety", "Scheduling"],
  outreach: ["Partners", "Media", "Invitations", "Tickets"],
  program: ["Tours", "Talks", "Workshops", "Performances"],
  review: ["Feedback", "Attendance", "Impact", "Archive"],
};
for (const [id, children] of Object.entries(groups)) {
  add("project", id, id[0].toUpperCase() + id.slice(1));
  for (const title of children) add(id, title.toLowerCase(), title);
}

add("assembly", "base", "Base");
add("assembly", "frame", "Frame");
add("assembly", "panel", "Panel");
// Give twelve workstreams three tasks each to exercise the third plane.
for (const group of ["research", "design", "operations", "outreach"]) {
  for (const title of groups[group].slice(0, 3)) {
    for (const stage of ["Plan", "Draft", "Check"]) {
      const key = title.toLowerCase();
      add(key, key + stage, title + " " + stage);
    }
  }
}

// Five rolled-up requirements, three in the same subgroup, plus internal edges.
relations.push(
  ["assembly", "requires", "materials"],
  ["base", "requires", "materials"],
  ["panel", "requires", "materials"],
  ["lighting", "requires", "tools"],
  ["mounts", "requires", "storage"],
  ["panel", "requires", "frame"],
  ["assembly", "requires", "base"],
  ["assembly", "requires", "frame"],
);
for (const [a, b] of [["design", "research"], ["operations", "components"],
  ["outreach", "program"], ["review", "operations"], ["program", "design"]]) {
  relations.push([a, "depends_on", b]);
}
