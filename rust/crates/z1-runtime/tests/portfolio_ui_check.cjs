// Static & DOM-level verification for the 3-Tier Portfolio Cockpit in warroom_ui.html.
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const assert = require("node:assert/strict");

const html = fs.readFileSync(path.join(__dirname, "../assets/warroom_ui.html"), "utf8");
const script = html.split("<script>")[1].split("</script>")[0];
// 1. Validate complete JS syntax inside the embedded single <script> tag.
new vm.Script(script);

// 2. Verify all critical 3-tier portfolio IDs exist uniquely in HTML.
const requiredIds = [
  "navPortfolio",
  "viewPortfolio",
  "pfScopeTabs",
  "pfPmSummary",
  "pfGrandPane",
  "pfGrandKpis",
  "pfMasterCards",
  "chartGrandEquity",
  "pfGrandContrib",
  "pfGrandSleeveRows",
  "pfMasterPane",
  "pfMasterTitle",
  "pfMasterKpis",
  "chartMasterCompare",
  "pfMasterLegend",
  "pfMasterContrib",
  "pfMasterSleeveRows",
  "masterEditDialog",
  "createSleeveDialog",
  "csHistoryBox",
  "csModeResume",
  "csModeFresh",
  "sleeveBudgetDialog",
  "subBreadcrumb",
  "btnBackToPortfolio",
  "btnDrainToggle",
  "btnGrandToAnalytics",
  "btnGrandCashflow",
  "pfGrandCashflowChips",
  "pfGrandCashflowRows",
  "pfToggleVoidGrand",
  "btnMasterToAnalytics",
  "btnMasterCashflow",
  "pfMasterCashflowChips",
  "pfMasterCashflowRows",
  "pfToggleVoidMaster",
  "btnMasterEditOpening",
  "btnMasterToCashflow",
  "openingEditDialog",
  "openingEditForm",
  "oeAmount",
  "oePreviewBox",
  "cashflowDialog",
  "cashflowForm",
  "cfModeTabs",
  "cfMasterSelect",
  "cfToMasterWrap",
  "cfToMasterLbl",
  "cfToMasterSelect",
  "cfAmount",
  "cfQuickBtns",
  "cfOverrideWrap",
  "cfAllowBelowInv",
  "cfOverrideLbl",
  "cfEffectiveLocal",
  "cfNote",
  "cfPreviewBox",
  "cfErr",
  "btnCashflowSubmit",
  "anaScopeTabs",
  "anaSummaryStrip",
  "chartDailyCf",
  "anaMonthlyVolCard",
  "anaMonthlyVolTitle",
  "anaMonthlyVolSub",
  "anaMonthlyVolBadge",
  "anaMonthlyVolHead",
  "anaMonthlyVolRows",
  "anaMonthlyVolFoot",
  "anaAttributionCard",
  "anaAttrRows",
];
for (const id of requiredIds) {
  const count = html.split('id="' + id + '"').length - 1;
  assert.equal(count, 1, `Expected unique id="${id}", found ${count}`);
}

// 3. Verify apiPost excludes engine_id injection on /api/portfolio/* routes (deny_unknown_fields safety).
assert.match(script, /isPortfolioRoute\s*=\s*String\(path\s*\|\|\s*""\)\.indexOf\("\/api\/portfolio\/"\)\s*===\s*0/);
assert.match(script, /\/api\/portfolio\/overview/);
assert.match(script, /\/api\/portfolio\/masters/);
assert.match(script, /\/api\/portfolio\/cashflow/);
assert.match(script, /\/api\/portfolio\/transfer/);
assert.match(script, /\/api\/portfolio\/cashflow\/void/);
assert.match(script, /\/api\/portfolio\/cashflow\/opening/);
assert.match(script, /\/api\/portfolio\/sleeves/);
assert.match(script, /\/api\/portfolio\/sleeves\/budget/);
assert.match(script, /\/api\/portfolio\/sleeves\/drain/);
assert.match(script, /\/api\/portfolio\/sleeves\/archive/);
assert.match(script, /function drawMonthlyVolumeBars\(/);
assert.match(script, /function renderMonthlyVolumeCard\(/);

// 4. Verify CONVEX OS Institutional Desk branding & decluttered defaults (collapsible drawers + archived hidden by default).
assert.equal(html.includes("<title>CONVEX OS"), true, "CONVEX OS title must exist");
assert.equal(html.includes('aria-label="CONVEX OS"'), true, "CONVEX OS topbar brand must exist");
assert.equal((html.match(/<details class="pf-drawer"/g) || []).length, 3, "Expected 3 collapsible drawers (2 Cashflow Ledgers + 1 Paper Option Learning Journal)");
assert.equal(/id="pfToggleArchivedGrand"[^>]*checked/.test(html), false, "Archived toggle (Grand) must default to unchecked");
assert.equal(/id="pfToggleArchivedMaster"[^>]*checked/.test(html), false, "Archived toggle (Master) must default to unchecked");

console.log(`Portfolio UI checks passed: ${requiredIds.length} unique 3-tier DOM IDs, CONVEX OS theme, JS syntax & API contract verified.`);
