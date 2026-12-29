<script>
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import {
    PartyPopper,
    Mail,
    LockKeyhole,
    Eye,
    EyeOff,
    ArrowUpRight,
    ArrowRight,
    KeyRound,
    ShieldCheck,
  } from "@lucide/svelte";
  let workspace = $state.raw(null);
  import { api } from "./api";
  import { observe, login, logout, reset, problem } from "./lime";
  let {
    active = $bindable(false),
    speaking = $bindable(false),
    sharing = $bindable(false),
    visible = true,
  } = $props();
  let user = $state.raw(undefined),
    email = $state(""),
    password = $state(""),
    reveal = $state(false),
    challenge = $state.raw(null),
    otp = $state(""),
    busy = $state(false),
    recovery = $state(false);
  let error = $state(""),
    notice = $state("");
  let hub = $state();
  function clear() {
    notice = error = "";
  }
  onMount(() => {
    const off = listen("party-tray", () => {
      hub?.leave();
      password = otp = "";
    });
    const stop = observe((u) => {
      user = u;
      if (u) {
        workspace ??= import("./PartyHub.svelte");
        email = password = otp = "";
        challenge = null;
        recovery = false;
      }
    });
    return () => {
      off.then((unlisten) => unlisten());
      stop();
    };
  });
  async function submit(e) {
    e.preventDefault();
    if (busy) return;
    clear();
    busy = true;
    try {
      if (recovery) {
        await reset(email);
        notice = "Check your inbox and spam folder for a reset link.";
      } else if (challenge) {
        await challenge(otp.trim());
        challenge = null;
      } else {
        challenge = await login(email, password);
        password = "";
        reveal = false;
      }
    } catch (e) {
      error = problem(e);
      otp = "";
      password = "";
    } finally {
      busy = false;
    }
  }
  async function account(action) {
    clear();
    if (action === "recover") {
      recovery = true;
      password = "";
      reveal = false;
    }
    try {
      await api("party." + action);
    } catch {
      error = "Could not open Lime Studio in your browser.";
    }
  }
  async function signout() {
    hub?.leave();
    busy = true;
    try {
      await logout();
    } catch {
      error = "Could not log out. Please try again.";
    } finally {
      busy = false;
    }
  }
</script>

<div class="party">
  {#if user === undefined}
    <div class="wait" role="status">Checking your Lime Studio session…</div>
  {:else if !user}
    <div class="gate">
      <form class="auth" onsubmit={submit}>
        <div class="badge">
          {#if challenge || recovery}<KeyRound size={25} />{:else}<PartyPopper
              size={26}
            />{/if}
        </div>
        <h2>
          {challenge
            ? "Two-step verification"
            : recovery
              ? "Reset your password"
              : "Sign in to Party"}
        </h2>
        <p>
          {challenge
            ? "Enter the six-digit code from your authenticator."
            : recovery
              ? "Choose “Forgot password?” on the Lime Studio sign-in page, or request a reset email here."
              : "Use your Lime Studio account for group chat and voice."}
        </p>
        {#if challenge}
          <label for="party-otp">Authenticator code</label>
          <div class="field">
            <ShieldCheck size={18} /><input
              id="party-otp"
              bind:value={otp}
              required
              pattern="[0-9]{6}"
              maxlength="6"
              inputmode="numeric"
              autocomplete="one-time-code"
              placeholder="000000"
            />
          </div>
        {:else}
          <label for="party-email">Email address</label>
          <div class="field">
            <Mail size={17} /><input
              id="party-email"
              type="email"
              placeholder="you@example.com"
              autocomplete="username"
              maxlength="254"
              bind:value={email}
              required
            />
          </div>
          {#if !recovery}
            <div class="pair">
              <label for="party-password">Password</label><button
                class="link"
                type="button"
                disabled={busy}
                onclick={() => account("recover")}
              >
                Forgot Password?<ArrowUpRight size={13} />
              </button>
            </div>
            <div class="field">
              <LockKeyhole size={17} /><input
                id="party-password"
                type={reveal ? "text" : "password"}
                placeholder="Enter your password"
                autocomplete="current-password"
                bind:value={password}
                required
              /><button
                type="button"
                class="tool"
                title={reveal ? "Hide password" : "Show password"}
                onclick={() => (reveal = !reveal)}
              >
                {#if reveal}<EyeOff size={17} />{:else}<Eye size={17} />{/if}
              </button>
            </div>
          {/if}
        {/if}
        {@render status()}
        <button class="primary submit" disabled={busy}>
          {busy
            ? "Please wait…"
            : challenge
              ? "Verify code"
              : recovery
                ? "Send reset link"
                : "Sign in"}<ArrowRight size={17} />
        </button>
        {#if challenge || recovery}
          <button
            type="button"
            class="link foot"
            disabled={busy}
            onclick={() => {
              challenge = null;
              recovery = false;
              otp = "";
              clear();
            }}
          >
            Back to sign in
          </button>
        {:else}
          <div class="foot">
            New to Lime Studio? <button
              class="link"
              type="button"
              onclick={() => account("signup")}
            >
              Create Account<ArrowUpRight size={14} />
            </button>
          </div>
        {/if}
      </form>
    </div>
  {:else}
    {#key user.uid}
      {#await workspace}
        <div class="wait">Opening conversations…</div>
      {:then module}
        <module.default
          bind:this={hub}
          {user}
          bind:active
          bind:speaking
          bind:sharing
          {visible}
          {signout}
        />
      {:catch}
        <div class="wait">
          Could not load Party.<button
            onclick={() => (workspace = import("./PartyHub.svelte"))}
          >
            Retry
          </button>
        </div>
      {/await}
    {/key}
    {@render status()}
  {/if}
</div>
{#snippet status()}
  {#if error}<p role="alert">{error}</p>{:else if notice}<p role="status">
      {notice}
    </p>{/if}
{/snippet}

<style>
  .party {
    padding: 0 calc(var(--pad) - var(--gutter)) var(--pad) var(--pad);
  }
  .gate,
  .wait {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-direction: column;
    gap: 12px;
    min-height: clamp(370px, calc(100vh - 224px), 720px);
  }
  .wait {
    min-height: 200px;
    color: var(--mute);
  }
  .auth {
    background: var(--bar);
    border-radius: 16px;
    box-shadow: inset 0 1px var(--edge);
  }
  .auth {
    width: min(100%, 416px);
    padding: 30px 32px;
  }
  h2,
  p {
    margin: 0;
  }
  h2 {
    font-size: 23px;
    letter-spacing: -0.7px;
  }
  p {
    color: var(--mute);
    line-height: 1.55;
    margin-top: 8px;
    font-size: 13px;
  }
  .badge {
    display: grid;
    place-items: center;
    flex: none;
    color: var(--tone);
    background: color-mix(in srgb, var(--accent) 15%, transparent);
    width: 50px;
    height: 50px;
    border-radius: 16px;
    margin-bottom: 20px;
  }
  label,
  .pair {
    display: flex;
    margin: 20px 0 8px;
    align-items: center;
    font-size: 13px;
    font-weight: 600;
    justify-content: space-between;
  }
  .pair label {
    margin: 0;
  }
  .link {
    display: inline-flex;
    min-height: 0;
    padding: 0;
    background: transparent;
    color: var(--tone);
    font-size: 13px;
    gap: 3px;
  }
  .link:hover {
    text-decoration: underline;
  }
  .field,
  .foot {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .field {
    background: var(--layer);
    color: var(--mute);
    padding: 0 12px;
    min-height: 44px;
    border-radius: 10px;
  }
  .field:focus-within {
    background: var(--high);
  }
  input {
    padding: 0;
    flex: 1;
    min-width: 0;
    width: 100%;
    color: var(--ink);
    font-weight: 450;
    user-select: text;
  }
  input::placeholder {
    color: var(--dim);
  }
  .field .tool {
    margin-right: -6px;
  }
  .submit {
    margin: 24px 0 0;
    width: 100%;
    height: 44px;
  }
  .foot {
    justify-content: center;
    margin: 21px auto 0;
    font-size: 13px;
    color: var(--mute);
    gap: 6px;
  }
  p[role="alert"] {
    color: var(--danger);
    margin: 14px 0 0;
  }
  p[role="status"] {
    color: var(--tone);
    margin: 14px 0 0;
  }
  @media (max-height: 680px) {
    .auth {
      padding: 22px 26px;
    }
    .badge {
      display: none;
    }
    .gate {
      min-height: 0;
    }
    .foot {
      margin-top: 14px;
    }
  }
</style>
