import { VaultBrowser } from './VaultBrowser';
import { useEffect, useState } from "react";
import { readVersion } from "./version";

import type { Graph } from "./Graph";

export function App({ graph }: { graph?: typeof Graph } = {}) {
  const [version, setVersion] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);

  function load() {
    setFailed(false);
    readVersion().then(setVersion, () => setFailed(true));
  }

  useEffect(load, []);

  return (
    <>
      <VaultBrowser graph={graph} logo={<svg aria-hidden="true" width="84" height="84" viewBox="-64 -64 128 128">
          {["#17695e", "#268379", "#52aa95", "#db924c", "#e5ab67", "#206960"].map(
            (fill, i) => <path key={fill} fill={fill} transform={`rotate(${60*i})`} d="M0 -62 L31 -40 L0 -15 Z" />
          )}
        </svg>} />
      <footer role="status">
        {failed ? (
          <>Couldn’t load version <button onClick={load}>Retry</button></>
        ) : version ? `Version ${version}` : "Loading version…"}
      </footer>
    </>
  );
}
