import { initializeApp } from 'firebase/app'
import { initializeAuth, onAuthStateChanged, signInWithEmailAndPassword, signOut,
  sendPasswordResetEmail, getMultiFactorResolver, TotpMultiFactorGenerator } from 'firebase/auth'
import { api } from './api'

const config = {
  apiKey: 'AIzaSyC6cW2KCNiUJa_Sko9Qhzb5kyRneqeGUBA',
  authDomain: 'lime-studio-e4e11.firebaseapp.com',
  projectId: 'lime-studio-e4e11',
  storageBucket: 'lime-studio-e4e11.firebasestorage.app',
  messagingSenderId: '259866727990',
  appId: '1:259866727990:web:a2fee1e6152a676d296a97'
}

// Firebase Auth persistence adapter. Only the main webview owns an Auth instance.
// SDK AuthUser records go through Square's encrypted vault rather than Web Storage.
class VaultPersistence {
  static type = 'LOCAL'
  type = 'LOCAL'
  async _isAvailable() { return true }
  async _get(key) { return key.startsWith('firebase:authUser:') ? api('party.session') : null }
  async _set(key,session) {
    if (key.startsWith('firebase:authUser:')) await api('party.persist',{session})
  }
  async _remove(key){ await this._set(key,null) }
  _addListener() {}
  _removeListener() {}
}
export const app=initializeApp(import.meta.env.MODE==='party-qa'?{...config,projectId:'demo-square-party'}:config,'square-party')
const auth=initializeAuth(app,{persistence:VaultPersistence})
export function observe(callback){ return onAuthStateChanged(auth,callback) }
export async function login(email,password){
  try{ await signInWithEmailAndPassword(auth,email.trim(),password) }
  catch(e){
    if(e.code!=='auth/multi-factor-auth-required')throw e
    const resolver=getMultiFactorResolver(auth,e)
    const hint=resolver.hints.find(f=>f.factorId===TotpMultiFactorGenerator.FACTOR_ID)
    if(!hint)throw e
    return code=>resolver.resolveSignIn(TotpMultiFactorGenerator.assertionForSignIn(hint.uid,code))
  }
}
export async function checkSession(){
  await auth.authStateReady()
  if(!auth.currentUser)throw new Error('Sign in again.')
  await auth.currentUser.reload()
  await auth.currentUser.getIdToken()
}
export async function logout(){await signOut(auth)}
export function reset(email){return sendPasswordResetEmail(auth,email.trim())}
export function problem(e){
  switch(e?.code){
    case 'auth/invalid-email':return 'Enter a valid email address.'
    case 'auth/invalid-credential':case 'auth/user-not-found':case 'auth/wrong-password':return 'Check your email and password and try again.'
    case 'auth/invalid-verification-code':case 'auth/invalid-totp-code':return 'Check the six-digit code in your authenticator.'
    case 'auth/multi-factor-auth-required':return 'This account uses an unsupported verification method.'
    case 'auth/too-many-requests':return 'Too many attempts. Please wait before trying again.'
    case 'auth/user-disabled':return 'This account has been disabled.'
    case 'auth/network-request-failed':return 'Could not reach Lime Studio. Check your connection.'
    case 'auth/operation-not-allowed':case 'auth/app-not-authorized':case 'auth/invalid-api-key':return 'Lime Studio has not enabled sign-in for this app.'
    default:return 'Lime Studio could not complete this request. Try signing in again.'
  }
}

