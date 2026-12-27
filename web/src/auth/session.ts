import { ErrorResponse, UserManager, WebStorageStateStore, type User } from 'oidc-client-ts';
import { returnPath } from './returnPath.ts';

const BASE = import.meta.env.BASE_URL;
const ROOT = `${window.location.origin}${BASE}`;
const CALLBACK = 'signin-callback';

// In localStorage, so that the page stays signed in between visits and opens without a network.
const store = new WebStorageStateStore({ store: window.localStorage });
const manager = new UserManager({
  authority: import.meta.env.VITE_OIDC_AUTHORITY || 'https://www.lemontree.asia/sso/identity',
  client_id: 'algofun_web',
  redirect_uri: `${ROOT}${CALLBACK}`,
  post_logout_redirect_uri: ROOT,
  scope: 'openid profile offline_access',
  automaticSilentRenew: false,
  // The id_token carries only "sub".
  loadUserInfo: true,
  userStore: store,
});

export interface Account {
  name: string;
}

export interface Start {
  account: Account | null;
  /** Why the sign-in did not work. */
  problem?: string;
}

const messageOf = (error: unknown) => (error instanceof Error ? error.message : String(error));

/** Reads the saved sign-in; on the way back from Next.SSO finishes it first. Has to run before the router reads the address. */
export async function startSession(): Promise<Start> {
  let problem: string | undefined;
  if (window.location.pathname === BASE + CALLBACK) {
    let path = '/';
    try {
      path = returnPath((await manager.signinRedirectCallback()).state);
    } catch (error) {
      problem = `登录没有完成：${messageOf(error)}`;
    }
    window.history.replaceState(null, '', BASE + path.slice(1));
  }
  const user = await manager.getUser().catch(() => null);
  if (!user) return { account: null, problem };
  // Another tab has signed out.
  window.addEventListener('storage', ({ key, newValue }) => {
    if (key?.endsWith(`user:${manager.settings.authority}:${manager.settings.client_id}`) && !newValue) window.location.reload();
  });
  void renew();
  const { name, preferred_username: login } = user.profile;
  return { account: { name: name || login || '已登录' } };
}

/** Asks Next.SSO whether the sign-in still counts, once the token has expired. Without a network the page stays open. */
async function renew() {
  // Every refresh token works once, so only one tab may use it.
  await navigator.locks.request('algofun.renew', async () => {
    const user: User | null = await manager.getUser();
    if (!user?.expired) return;
    try {
      await manager.signinSilent();
    } catch (error) {
      if (!(error instanceof ErrorResponse) || error.error !== 'invalid_grant') return;
      await manager.removeUser();
      window.location.reload();
    }
  });
}

export function signIn(): Promise<void> {
  const { pathname, search } = window.location;
  return manager.signinRedirect({ state: { path: pathname.startsWith(BASE) ? pathname.slice(BASE.length - 1) + search : '/' } });
}

export async function signOut(): Promise<void> {
  const user = await manager.getUser();
  await manager.removeUser();
  try {
    await manager.signoutRedirect({ id_token_hint: user?.id_token });
  } catch {
    // Next.SSO cannot be reached; this page is signed out all the same.
    window.location.reload();
  }
}
