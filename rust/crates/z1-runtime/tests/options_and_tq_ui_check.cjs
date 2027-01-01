// Static DOM verification for Release 2.8 Option Advisor + Monthly CF Ledger + TransisQuant History tabs,
// PLUS cross-repo contract verification against TransisQuant's real `normalizeBinanceCsvRows` parser.
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const { pathToFileURL } = require("node:url");

const html = fs.readFileSync(path.join(__dirname, "../assets/warroom_ui.html"), "utf8");
const script = html.split("<script>")[1].split("</script>")[0];
new vm.Script(script);

// 1. Verify all Release 2.8 DOM IDs exist uniquely in warroom_ui.html.
const requiredIds = [
  "navOptions",
  "navTqhistory",
  "viewOptions",
  "viewTqhistory",
  "optWarnBanner",
  "optInvQtyVal",
  "optInvCostSub",
  "optInvariantVal",
  "optInvariantSub",
  "optCurMonthLbl",
  "optCurMonthVal",
  "optCurMonthSub",
  "optAvailCfVal",
  "optAvailCfSub",
  "optStateTitle",
  "optStructBadge",
  "optStateRationale",
  "optTicketsBox",
  "optCompressionLine",
  "optRatchetSrc",
  "optRatchetBadge",
  "optRatchetMetrics",
  "optRatchetGuidancePm",
  "optRatchetGuidanceStd",
  "optShortFutInput",
  "btnOptApplyShortFut",
  "btnOptResetPeak",
  "optHeldLoginTag",
  "optHeldBody",
  "optUnderlyingSel",
  "optExpirySel",
  "optOnlyQuarterlyChk",
  "optFocusEmChk",
  "btnOptRefreshBoard",
  "optSpotVal",
  "optDatedFutSub",
  "optAtmVal",
  "optAtmSub",
  "optEmVal",
  "optEmSub",
  "optO3Val",
  "optO3Sub",
  "optBoardBody",
  "optLedgerTotalBadge",
  "optCfForm",
  "optCfKind",
  "optCfMonth",
  "optCfSymbol",
  "optCfQty",
  "optCfUnitPx",
  "optCfAmount",
  "optCfNote",
  "btnOptCfSubmit",
  "optMonthlySummaryBody",
  "optCfEntriesBody",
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

// 2. Verify apiPost treats /api/options/* and /api/history/* as global routes (no engine_id injection -> deny_unknown_fields safe).
assert.match(script, /\/api\/options\//);
assert.match(script, /\/api\/history\//);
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
    assert.equal(result.ok, true, `Expected TransisQuant normalizeBinanceCsvRows ok === true, error=${result.error}`);
    assert.equal(result.summary.errorCount, 0, `Expected 0 errors, got: ${JSON.stringify(result.errors)}`);
    assert.equal(result.summary.validCount, 6);

    const byId = Object.fromEntries(result.fills.map((t) => [t.externalFillId, t]));
    assert.equal(byId["bn-spot-ETHUSDC-6001"].assetType, "spot");
    assert.equal(byId["bn-fut-ETHUSDC-7001"].assetType, "future");
    assert.equal(byId["bn-fut-ETHUSDT_270326-7002"].assetType, "future");
    assert.equal(byId["bn-fut-ETHUSDT_270326-7002"].expiryDate, "2027-03-26");
    assert.equal(byId["bn-cm-SOLUSD_PERP-8001"].assetType, "future");
    assert.equal(byId["bn-opt-9001"].assetType, "option");
    assert.equal(byId["bn-opt-9001"].optionType, "put");
    assert.equal(byId["bn-opt-9001"].strike, 1750);
    assert.equal(byId["bn-opt-9001"].expiryDate, "2027-03-26");
    assert.equal(byId["bn-opt-9002"].assetType, "option");
    assert.equal(byId["bn-opt-9002"].optionType, "call");
    assert.equal(byId["bn-opt-9002"].strike, 2250);
    console.log("TransisQuant normalizeBinanceCsvRows parity check passed: 6/6 spot, perp, dated future, coin-m, and option rows normalized with 0 errors.");
  }
  console.log(`Options & TQ History UI checks passed: ${requiredIds.length} unique DOM IDs verified.`);
})();
