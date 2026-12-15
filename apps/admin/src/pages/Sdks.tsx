const SDKS = [
  {
    id: 'rust',
    name: 'Rust',
    description:
      'Self-contained workspace: rust-sdk plus api-contracts, crypto-core, domain, licensing-core, and update-core. Activate, validate, offline leases, and update check/download.',
    href: '/sdk/softmanager-sdk-rust.zip',
    docs: 'https://github.com/pradiptac/softmanager/blob/main/docs/SDK_RUST.md',
    source: 'https://github.com/pradiptac/softmanager/tree/main/crates/rust-sdk',
  },
  {
    id: 'go',
    name: 'Go',
    description: 'Go client for company desktop apps — same lease and update protocol as Rust.',
    href: '/sdk/softmanager-sdk-go.zip',
    docs: 'https://github.com/pradiptac/softmanager/blob/main/docs/SDK_GO.md',
    source: 'https://github.com/pradiptac/softmanager/tree/main/sdks/go',
  },
  {
    id: 'csharp',
    name: 'C# / .NET',
    description: '.NET 8 SoftmanagerClient for activate, validate, leases, and downloads.',
    href: '/sdk/softmanager-sdk-csharp.zip',
    docs: 'https://github.com/pradiptac/softmanager/blob/main/docs/SDK_CSHARP.md',
    source: 'https://github.com/pradiptac/softmanager/tree/main/sdks/csharp',
  },
  {
    id: 'cpp',
    name: 'C++17',
    description: 'Header + static library style SDK with CMake for native Windows/desktop apps.',
    href: '/sdk/softmanager-sdk-cpp.zip',
    docs: 'https://github.com/pradiptac/softmanager/blob/main/docs/SDK_CPP.md',
    source: 'https://github.com/pradiptac/softmanager/tree/main/sdks/cpp',
  },
  {
    id: 'swift',
    name: 'Swift (iOS / macOS)',
    description:
      'Thin licensing client: activate, validate, deactivate, and offline Ed25519 leases. Not for App Store update delivery.',
    href: '/sdk/softmanager-sdk-swift.zip',
    docs: 'https://github.com/pradiptac/softmanager/blob/main/docs/SDK_SWIFT.md',
    source: 'https://github.com/pradiptac/softmanager/tree/main/sdks/swift',
  },
  {
    id: 'kotlin',
    name: 'Kotlin (Android / JVM)',
    description:
      'Thin licensing client for Android/JVM. Softmanager does not push Play Store APKs — licensing only.',
    href: '/sdk/softmanager-sdk-kotlin.zip',
    docs: 'https://github.com/pradiptac/softmanager/blob/main/docs/SDK_KOTLIN.md',
    source: 'https://github.com/pradiptac/softmanager/tree/main/sdks/kotlin',
  },
  {
    id: 'vectors',
    name: 'Shared test vectors',
    description: 'Cross-language JSON fixtures for lease and API conformance tests.',
    href: '/sdk/softmanager-sdk-test-vectors.zip',
    docs: 'https://github.com/pradiptac/softmanager/tree/main/sdks/shared-test-vectors',
    source: 'https://github.com/pradiptac/softmanager/tree/main/sdks/shared-test-vectors',
  },
] as const

export function SdksPage() {
  return (
    <div>
      <section className="panel">
        <h2>Client SDKs</h2>
        <p className="muted">
          Download Softmanager client SDKs for licensing (and desktop updates). Swift/Kotlin are
          licensing-only for mobile. Each archive matches the sources on <code>main</code>.
        </p>
      </section>
      <div className="grid-2">
        {SDKS.map((sdk) => (
          <section key={sdk.id} className="panel">
            <h2>{sdk.name}</h2>
            <p className="muted">{sdk.description}</p>
            <div className="actions" style={{ marginTop: '0.85rem' }}>
              <a className="btn-link" href={sdk.href} download>
                Download ZIP
              </a>
              <a className="btn-link secondary" href={sdk.docs} target="_blank" rel="noreferrer">
                Docs
              </a>
              <a className="btn-link secondary" href={sdk.source} target="_blank" rel="noreferrer">
                Source
              </a>
            </div>
          </section>
        ))}
      </div>
    </div>
  )
}
