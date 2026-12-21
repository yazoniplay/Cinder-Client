package dev.cinder.module;

/** A toggleable client feature. Hooks run only when the enabled state actually changes. */
public abstract class CinderModule {
	private final String id;
	private final String displayName;
	private boolean enabled;

	protected CinderModule(String id, String displayName) {
		this.id = id;
		this.displayName = displayName;
	}

	public final String id() {
		return id;
	}

	public final String displayName() {
		return displayName;
	}

	public final boolean isEnabled() {
		return enabled;
	}

	public final void setEnabled(boolean enabled) {
		if (this.enabled == enabled) {
			return;
		}
		this.enabled = enabled;
		if (enabled) {
			onEnable();
		} else {
			onDisable();
		}
	}

	protected void onEnable() {
	}

	protected void onDisable() {
	}
}
