import {
  initializeFirestore,
  connectFirestoreEmulator,
  collection,
  doc,
  onSnapshot,
  where,
  query,
  orderBy,
  limit,
  startAfter,
  getDoc,
  getDocs,
  setDoc,
  addDoc,
  updateDoc,
  deleteDoc,
  serverTimestamp,
  arrayUnion,
  arrayRemove,
  writeBatch,
  runTransaction,
} from "firebase/firestore";
import { validPhoto } from "./partyPhoto";

export const groups = "squareParties",
  friends = "squareFriends";
export const cleanHandle = (value) =>
  value.trim().toLowerCase().replace(/^@/, "");
export const handleOK = (value) => /^[a-z0-9_]{3,24}$/.test(value);
let emulated = false;
export function partyData(app, uid) {
  const db = initializeFirestore(app, { ignoreUndefinedProperties: false });
  if (import.meta.env.MODE === "party-qa" && !emulated) {
    connectFirestoreEmulator(db, "127.0.0.1", 8787);
    emulated = true;
  }
  const profile = (id) => doc(db, "squareProfiles", id);
  const handle = (id) => doc(db, "squareHandles", id);
  const room = (key) => doc(db, key);
  const calls = (key) => collection(room(key), "calls");
  const messages = (key) => collection(room(key), "messages");
  function person(snap) {
    const p = snap.data();
    return p
      ? {
          name: p.name,
          handle: p.handle,
          photo: validPhoto(p.photo) ? p.photo : "",
        }
      : null;
  }
  function message(d) {
    const value = d.data({ serverTimestamps: "estimate" });
    return {
      ...value,
      id: d.id,
      time: value.at?.toMillis() || Date.now(),
      pending: d.metadata.hasPendingWrites,
    };
  }
  const pageSize = 50;
  const page = (s) => ({
    rows: s.docs.map(message).reverse(),
    cursor: s.size === pageSize ? s.docs.at(-1) : null,
  });
  return {
    watchPerson: (id, fn, fail) =>
      onSnapshot(profile(id), (s) => fn(person(s)), fail),
    watchList: (kind, fn, fail) =>
      onSnapshot(
        query(collection(db, kind), where("members", "array-contains", uid)),
        { includeMetadataChanges: true },
        (s) => {
          // An optimistic membership can arrive before rules allow the child listeners.
          if (!s.metadata.hasPendingWrites)
            fn(
              s.docs.map((d) => ({
                ...d.data(),
                key: d.ref.path,
                group: kind === groups,
              })),
            );
        },
        fail,
      ),
    async saveProfile(name, username, photo, first) {
      const h = cleanHandle(username);
      if (!handleOK(h))
        throw Error(
          "Use 3–24 letters, numbers or underscores for your username.",
        );
      if (!name.trim() || name.trim().length > 28)
        throw Error("Choose a display name of up to 28 characters.");
      const p = { handle: h, name: name.trim(), photo };
      if (!first) return updateDoc(profile(uid), p);
      await runTransaction(db, async (t) => {
        if ((await t.get(handle(h))).exists())
          throw Error("That username is taken.");
        t.set(handle(h), { uid });
        t.set(profile(uid), p);
      });
    },
    async request(username) {
      const h = cleanHandle(username);
      if (!handleOK(h)) throw Error("Enter a Party username.");
      const other = (await getDoc(handle(h))).data()?.uid;
      if (!other) throw Error("No Party profile found for that username.");
      if (other === uid) throw Error("Enter a friend’s username.");
      await setDoc(doc(db, friends, [uid, other].sort().join(":")), {
        members: [uid, other],
        accepted: false,
      });
    },
    accept: (key) => updateDoc(room(key), { accepted: true }),
    dismiss: (key) => deleteDoc(room(key)),
    async create(name) {
      if (!name.trim()) throw Error("Choose a party name.");
      const party = { name: name.trim(), members: [uid], owner: uid };
      const ref = await addDoc(collection(db, groups), party);
      return { ...party, key: ref.path, group: true };
    },
    add: (key, id) =>
      updateDoc(room(key), { members: arrayUnion(id), change: id }),
    remove(key, id) {
      const batch = writeBatch(db);
      batch.update(room(key), { members: arrayRemove(id), change: id });
      batch.delete(doc(calls(key), id));
      return batch.commit();
    },
    watchMessages: (key, fn, fail) =>
      onSnapshot(
        query(messages(key), orderBy("at", "desc"), limit(pageSize)),
        { includeMetadataChanges: true },
        (s) => fn(page(s)),
        fail,
      ),
    older: async (key, cursor) =>
      page(
        await getDocs(
          query(
            messages(key),
            orderBy("at", "desc"),
            startAfter(cursor),
            limit(pageSize),
          ),
        ),
      ),
    send: (key, text) =>
      addDoc(messages(key), { sender: uid, text, at: serverTimestamp() }),
    watchCalls: (key, fn, fail) =>
      onSnapshot(
        calls(key),
        (s) =>
          fn(
            s.docs.map((d) => {
              const c = d.data({ serverTimestamps: "estimate" });
              return { ...c, uid: d.id, time: c.at?.toMillis() || 0 };
            }),
          ),
        fail,
      ),
    announce: (key, state) =>
      setDoc(doc(calls(key), uid), { ...state, at: serverTimestamp() }),
    async hangup(key, peer) {
      const ref = doc(calls(key), uid);
      await runTransaction(db, async (t) => {
        if ((await t.get(ref)).data()?.peer === peer) t.delete(ref);
      });
    },
  };
}
