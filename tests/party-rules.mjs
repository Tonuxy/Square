import assert from "node:assert/strict";
import { initializeApp } from "firebase/app";
import {
  getFirestore,
  connectFirestoreEmulator,
  doc,
  getDoc,
  setDoc,
  updateDoc,
  writeBatch,
  serverTimestamp,
  deleteDoc,
  setLogLevel,
  terminate,
} from "firebase/firestore";
setLogLevel("silent");
const key = crypto.randomUUID().replaceAll("-", "").slice(0, 20);
const [a, b, c] = ["Alice", "Bob", "Cat"].map((x) => x + key);
const clients = [a, b, c, null].map((uid) => {
  const db = getFirestore(
    initializeApp({ projectId: "demo-square-party" }, uid || "anon"),
  );
  connectFirestoreEmulator(
    db,
    "127.0.0.1",
    8787,
    uid ? { mockUserToken: { sub: uid } } : {},
  );
  return db;
});
const [A, B, C, anon] = clients;
const deny = (promise) =>
  assert.rejects(promise, (e) => e.code === "permission-denied");
const friend = (db) => doc(db, "squareFriends", a + ":" + b);
const group = (db) => doc(db, "squareParties", key);
const msg = (db) => doc(group(db), "messages", "one");
const call = (db) => doc(group(db), "calls", b);
async function register(db, uid, handle) {
  const batch = writeBatch(db);
  batch.set(doc(db, "squareHandles", handle), { uid });
  batch.set(doc(db, "squareProfiles", uid), {
    handle,
    name: "User",
    photo: "",
  });
  await batch.commit();
}
try {
  await register(A, a, "a" + key);
  await deny(register(B, b, "a" + key));
  await register(B, b, "b" + key);
  await register(C, c, "c" + key);
  await deny(getDoc(doc(anon, "squareProfiles", a)));
  await deny(updateDoc(doc(B, "squareProfiles", a), { name: "Spoof" }));
  await deny(setDoc(doc(A, "unrelated", "website"), { test: true }));
  await setDoc(friend(A), { members: [a, b], accepted: false });
  await deny(updateDoc(friend(A), { accepted: true }));
  await deny(getDoc(friend(C)));
  await deny(
    setDoc(doc(friend(A), "messages", "one"), {
      sender: a,
      text: "hi",
      at: serverTimestamp(),
    }),
  );
  await updateDoc(friend(B), { accepted: true });
  await setDoc(doc(friend(A), "messages", "one"), {
    sender: a,
    text: "hi",
    at: serverTimestamp(),
  });
  await deny(getDoc(doc(friend(C), "messages", "one")));
  await setDoc(group(A), { owner: a, members: [a], name: "Party" });
  await deny(updateDoc(group(A), { members: [a, c], change: c }));
  await updateDoc(group(A), { members: [a, b], change: b });
  await deny(updateDoc(group(B), { members: [a, b, c], change: c }));
  await deny(updateDoc(group(B), { members: [b], change: a }));
  await deny(
    setDoc(msg(B), { sender: a, text: "spoof", at: serverTimestamp() }),
  );
  await setDoc(msg(B), { sender: b, text: "hi", at: serverTimestamp() });
  assert.equal((await getDoc(msg(A))).data().text, "hi");
  await deny(getDoc(msg(C)));
  const presence = {
    peer: "sq-" + crypto.randomUUID(),
    muted: false,
    sharing: false,
    at: serverTimestamp(),
  };
  await deny(setDoc(call(A), presence));
  await setDoc(call(B), presence);
  await deny(getDoc(call(C)));
  const batch = writeBatch(A);
  batch.update(group(A), { members: [a], change: b });
  batch.delete(call(A));
  await batch.commit();
  await deny(getDoc(msg(B)));
  await deny(setDoc(call(B), presence));
  await deny(deleteDoc(msg(A)));
  await updateDoc(group(A), { members: [a, b], change: b });
  assert.equal((await getDoc(msg(B))).data().text, "hi");
  await updateDoc(group(B), { members: [a], change: b });
  await deny(getDoc(group(B)));
  await deny(updateDoc(group(B), { members: [a, b], change: b }));
  await deny(
    setDoc(doc(group(A), "messages", "too-long"), {
      sender: a,
      text: "a".repeat(2001),
      at: serverTimestamp(),
    }),
  );
  await deny(updateDoc(doc(A, "squareProfiles", a), { handle: "changed" }));
  await deny(getDoc(doc(anon, "squareHandles", "a" + key)));
  await deny(getDoc(doc(A, "otherService", key)));
  console.log("Party access rules passed");
} finally {
  await Promise.all(clients.map(terminate));
}
