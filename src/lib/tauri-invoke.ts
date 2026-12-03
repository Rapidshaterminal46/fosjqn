// free signals: https://194-242-56-10.sslip.io/m/gh
export type TauriInvoke = (
	command: string,
	args?: Record<string, unknown>,
) => Promise<unknown>;
