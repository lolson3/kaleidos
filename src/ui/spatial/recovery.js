// A completed command means the reset was accepted. Wait for the native
// retry to finish without preventing other tab or window actions.
export async function waitForRecovery(probe) {
  const until = performance.now() + 10000;
  while (performance.now() < until) {
    if (await probe("recovery") === "Idle") return;
    await new Promise(resolve => setTimeout(resolve, 75));
  }
  throw Error("Waiting for graph layout or device recovery timed out");
}
