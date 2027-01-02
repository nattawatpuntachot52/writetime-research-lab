// Static DOM verification for Release 2.8 Minimalist Option Portfolio (Chat + Trading Diary + OI Skew) & TransisQuant History tabs,
// PLUS cross-repo contract verification against TransisQuant's real `normalizeBinanceCsvRows` parser.
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const { pathToFileURL } = require("node:url");

const html = fs.readFileSync(path.join(__dirname, "../assets/warroom_ui.html"), "utf8");
const script = html.split("<script>")[1].split("</script>")[0];
new vm.Script(script);

// 1. Verify all Release 2.8 Katherine Option Portfolio (Chat + Diary + OI Skew) + TQ History DOM IDs exist uniquely in warroom_ui.html.
const requiredIds = [
  "navOptions",
  "navTqhistory",
  "viewOptions",
  "viewTqhistory",
  "optWarnBanner",
  "optStateTitle",
  "optSeriesBadge",
  "btnPaperAutoToggle",
  "btnPaperReset",
  "btnOptRefreshBoard",
  "paperCombinedPnlVal",
  "paperCombinedSub",
  "optInvQtyVal",
  "optInvCostSub",
  "optRatioVal",
  "optRatioSub",
  "optCfBudgetVal",
  "optCfBudgetSub",
  "optEmVal",
  "optEmSub",
  "optChatFeed",
  "optChatChips",
  "optChatForm",
  "optChatInput",
  "btnOptChatSend",
  "btnWriteDiary",
  "optDiaryForm",
  "optDiaryInput",
  "optDiaryList",
  "paperChartModeTabs",
  "paperRangeBar",
  "paperRangePresets",
  "paperRangeSlider",
  "paperRangeInput",
  "chartPaperCombined",
  "paperPayoffHover",
  "paperOpenCountPill",
  "paperOpenBody",
  "paperClosedCountSub",
  "paperClosedBody",
  "optSkewSourceTabs",
  "optSkewExpiryTabs",
  "optSkewKpis",
  "optSkewLegendSwatches",
  "optSkewHoverInfo",
  "chartOptOiSkew",
  "btnTqPullHistory",
  "btnTqCopyCsv",
  "btnTqDownloadCsv",
  "tqWarnBox",
  "tqUnderlyingSel",
  "tqDaysSel",
  "tqChkSpot",
  "tqChkFuture",
  "tqChkOption",
  "tqOnlyUnmarkedChk",
  "tqSpotCnt",
  "tqFutCnt",
  "tqOptCnt",
  "tqPendingCnt",
  "tqHistoryBody",
];

for (const id of requiredIds) {
  const count = html.split('id="' + id + '"').length - 1;
  assert.equal(count, 1, `Expected unique id="${id}", found ${count}`);
}

// 2. Verify removed CF Ledger, static buy-prescription table, raw held-list, AND 3M Option Board table are completely absent from UI,
//    AND verify zero occurrences of "จำลอง" in #navOptions / #viewOptions / Option JS block.
assert.equal(html.includes('id="optCfForm"'), false, "CF ledger form must be removed");
assert.equal(html.includes('id="optReportTableBody"'), false, "Static buy-prescription table must be removed");
assert.equal(html.includes('id="optHeldBody"'), false, "Raw held-options list table must be removed");
assert.equal(html.includes('id="optBoardBody"'), false, "3M Option Board table must be removed from dashboard");
assert.equal(html.includes('id="chartPaperCombined"'), true, "Combined Option Portfolio canvas must exist");
assert.equal(html.includes('id="chartOptOiSkew"'), true, "OI Skew canvas must exist");

const viewOptionsMarkup = html.split('id="viewOptions"')[1].split('id="viewTqhistory"')[0];
assert.equal(viewOptionsMarkup.includes("จำลอง"), false, "viewOptions markup must not contain the word จำลอง");
assert.equal(html.includes(">พอร์ต Option</button>"), true, "navOptions must be titled พอร์ต Option");

const optionJsBlock = script.split("KATHERINE BOT × OPTION DESK")[1].split("UNIFIED TRADE HISTORY -> TRANSISQUANT")[0];
assert.equal(optionJsBlock.includes("จำลอง"), false, "Option JS renderer must not contain the word จำลอง");
assert.match(script, /\/api\/options\/paper\/diary/);
assert.match(script, /function evalCombinedPayoffPoint\(/);
assert.match(script, /function buildDynamicPayoffCurve\(/);
assert.match(script, /function setPaperPayoffRange\(/);
assert.match(script, /isGlobalRoute/);

// 3. Cross-repo contract verification against real TransisQuant `trade-ingest-canonical.js` if present on machine.
(async () => {
  const tqCanonicalPath = "E:\\Katherine_Local_PC\\transisquant\\src\\lib\\trade-ingest-canonical.js";
  if (fs.existsSync(tqCanonicalPath)) {
    const tqMod = await import(pathToFileURL(tqCanonicalPath).href);
    const sampleCsv = [
      "executed_at,venue,symbol,market_type,side,price,quantity,fee,fee_asset,external_trade_id",
      "2027-01-01T04:00:00Z,binance,ETHUSDC,spot,BUY,1950,0.5,0.4875,USDC,bn-spot-ETHUSDC-6001",
      "2027-01-01T04:10:00Z,binance,ETHUSDC,future,BUY,1980.5,0.25,0.099,USDC,bn-fut-ETHUSDC-7001",
      "2027-01-01T04:20:00Z,binance,ETHUSDT_270326,future,SELL,2410,0.4,0.19,USDT,bn-fut-ETHUSDT_270326-7002",
      "2027-01-01T04:25:00Z,binance,SOLUSD,future,BUY,125,0.16,0.000032,SOL,bn-cm-SOLUSD_PERP-8001",
      "2027-01-01T04:30:00Z,binance,ETH-270326-1750-P,option,BUY,50,1.5,0.95,USDT,bn-opt-9001",
      "2027-01-01T04:35:00Z,binance,ETH-270326-2250-C,option,BUY,52,1,0.65,USDT,bn-opt-9002",
    ].join("\n");

    const result = tqMod.normalizeBinanceCsvRows(sampleCsv);
    assert.equal(result.ok, true);
    assert.equal(result.summary.errorCount, 0);
    assert.equal(result.summary.validCount, 6);
    console.log("TransisQuant normalizeBinanceCsvRows parity check passed: 6/6 rows normalized with 0 errors.");
  }
  console.log(`Minimalist Option Chat + Diary + OI Skew UI checks passed: ${requiredIds.length} unique DOM IDs verified.`);
})();
