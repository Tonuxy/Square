# Party tests

Use the Firebase CLI with Java 25 and set `SQUARE_FERN_DIR` to the external directory of the original sources. Start the isolated emulator from the project root.

```powershell
firebase emulators:start --only firestore --project demo-square-party --config firebase.party.json
```

In another terminal at the project root, run the rules tests and create two isolated WebView2 builds.

```powershell
node tests/party-rules.mjs
.\tests\build-party-qa.ps1
node tests/party-ui.mjs
```

The UI test uses simulated Firebase Authentication, synthetic microphones and a generated video. It runs both clients on this PC. Append `--online` to use the public PeerJS signaling service while keeping profiles and messages in the emulator. The deliberate access denial after a kick may show as HTTP 403.

The test app uses a separate build mode and unique Windows identifiers. Run the normal release script to regenerate production assets before bundling. Never publish emulator output or replace the live rules without comparing them with the current project rules first.
