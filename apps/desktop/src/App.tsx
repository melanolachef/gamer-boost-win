import type { ReactNode } from "react";
import type { Reading } from "./generated/Reading";
import { useSystemReport } from "./useSystemReport";

const GIB = 1024 ** 3;
const gib = (bytes: number) => `${(bytes / GIB).toFixed(1)} GiB`;

function Value<T>(props: { reading: Reading<T>; children: (value: T) => ReactNode }) {
  const { reading, children } = props;
  return reading.status === "available" ? (
    <>{children(reading.value)}</>
  ) : (
    <span className="unavailable" title={reading.reason}>
      Unavailable
    </span>
  );
}

function Card(props: { title: string; children: ReactNode }) {
  return (
    <section className="card">
      <h2>{props.title}</h2>
      {props.children}
    </section>
  );
}

export function App() {
  const { report, error } = useSystemReport();

  return (
    <main>
      <header>
        <h1>Gamer Boost Win</h1>
        <p>Early development build. Read-only: it does not change your system.</p>
      </header>
      {error && <p role="alert">Could not read the system: {error}</p>}
      {report && (
        <div className="grid">
          <Card title="Memory">
            <Value reading={report.memory}>
              {(memory) => (
                <>
                  <strong>{gib(memory.available)}</strong>
                  <span>available of {gib(memory.total)}</span>
                </>
              )}
            </Value>
          </Card>
          <Card title="Power scheme">
            <Value reading={report.powerScheme}>{(scheme) => <strong>{scheme.name}</strong>}</Value>
          </Card>
          <Card title="Processes">
            <Value reading={report.processCount}>{(count) => <strong>{count}</strong>}</Value>
          </Card>
          <Card title="Display adapters">
            <Value reading={report.gpus}>
              {(gpus) => (
                <ul>
                  {gpus.map((gpu, index) => (
                    <li key={index}>
                      <Value reading={gpu.name}>{(name) => name}</Value>
                      <Value reading={gpu.temperatureCelsius}>
                        {(temperature) => <strong>{temperature.toFixed(0)} °C</strong>}
                      </Value>
                    </li>
                  ))}
                </ul>
              )}
            </Value>
          </Card>
        </div>
      )}
    </main>
  );
}
