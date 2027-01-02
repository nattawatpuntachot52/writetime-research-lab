// Run with node. No API calls, browser session or account required.
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const html = fs.readFileSync(path.join(__dirname, "../assets/warroom_ui.html"), "utf8");
const script = html.split("<script>")[1].split("</script>")[0];
new vm.Script(script);
const nodes = {};
const $ = id => {
  assert.equal(html.split('id="' + id + '"').length, 2, id);
  return nodes[id] ||= {
    style: {},
    hiddenClass: true,
    classList: {
      toggle(cls, force) {
        if (cls === "hidden") nodes[id].hiddenClass = force === undefined ? !nodes[id].hiddenClass : !!force;
      }
    }
  };
};
const now = 1797309827000;
const context = { $, Date: class extends Date { static now() {return now;} } };
vm.createContext(context);
for (const fn of ["fmt","fmtComma","engineUnits","quoteHealth","activeDashAlert","monitorState"]) {
  const start = script.indexOf("  function " + fn + "(");
  assert.ok(start >= 0,fn);
  vm.runInContext(script.slice(start,script.indexOf("\n  }",start)+4),context);
}
const show=context.monitorState;
const snap={
  config:{symbol:"ETHUSDC"},telemetry:{running:true,last_price:1378.345},
  feed:{connected:true,as_of_ms:now,age_ms:33,timeout_ms:5000,fresh:true},
  rust_runtime:{kill_switch:"Normal"},
  risk_budget:{available:true,account_fresh:true,shared_eth:true,cap_usd:400,used_usd:399.92515,
    own_usd:163.31711,others_usd:236.60804,remaining_usd:0.07485,
    projection:{additional_qty:0,price:1378.34,qty:0.033,projected_usd:412.41037,fits_o12:false}}
};
show(snap);
assert.match(nodes.budgetLeft.textContent,/0\.07485/);
assert.equal(nodes.budgetQty.textContent,"0.000 ETH");
assert.match(nodes.budgetNext.textContent,/12\.41/);
assert.match(nodes.ledBook.className,/ on/);
show({...snap,feed:{...snap.feed,age_ms:4999,as_of_ms:now-100}});
assert.equal(nodes.quoteStatus.textContent,"ราคาค้าง");
assert.equal(nodes.heroMarkPx.textContent,"—");
assert.equal(nodes.budgetQty.textContent,"—");
assert.equal(nodes.ledBook.className,"led-item");
show({...snap,feed:{...snap.feed,as_of_ms:now-4500}});
assert.equal(nodes.quoteStatus.textContent,"ขาดการอัปเดต");
assert.equal(nodes.budgetLeft.textContent,"—");
show({...snap,risk_budget:{...snap.risk_budget,account_fresh:false}});
assert.equal(nodes.budgetQty.textContent,"—");
show({...snap,risk_budget:{...snap.risk_budget,available:false}});
assert.equal(nodes.budgetLeft.textContent,"—");
show({...snap,config:{symbol:"SOLUSD_PERP"},product_type:"COIN_M",feed:{...snap.feed,age_ms:12000,timeout_ms:20000},
  risk_budget:{...snap.risk_budget,shared_eth:false,cap_usd:240,used_usd:25,remaining_usd:215,
    projection:{additional_qty:25,qty:1,price:56.012,fits_o12:true,next_risk_usd:5}}});
assert.equal(nodes.budgetQty.textContent,"25 CTS");
assert.match(nodes.budgetNext.textContent,/56\.012/);
assert.equal(nodes.quoteStatus.textContent,"ราคาสด");
assert.equal(nodes.dashErr.textContent,"");
assert.equal(nodes.dashErr.hiddenClass,true);

// Release 2.7 live connectivity / feed outage banner checks
show({...snap,feed:{...snap.feed,connected:false,fresh:false,age_ms:120000,last_event_ms:now-120000}});
assert.match(nodes.dashErr.textContent,/ฟีดราคา Binance ขัดข้อง/);
assert.equal(nodes.dashErr.hiddenClass,false);
show({...snap,logged_in:true,rust_runtime:{kill_switch:"Normal",mode:"LIVE",user_ws_connected:false}});
assert.match(nodes.dashErr.textContent,/User Data Stream/);
assert.equal(nodes.dashErr.hiddenClass,false);
show({...snap,logged_in:true,rust_runtime:{kill_switch:"Normal",mode:"LIVE",user_ws_connected:true}});
assert.equal(nodes.dashErr.textContent,"");
assert.equal(nodes.dashErr.hiddenClass,true);
console.log("Dashboard checks passed: budget, cap, clock expiry, stale account, unavailable ledger, SOL, live outage banner.");
