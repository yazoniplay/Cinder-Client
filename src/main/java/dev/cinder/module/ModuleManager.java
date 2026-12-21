package dev.cinder.module;

import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Optional;

/** Registry of modules, kept in registration order. */
public final class ModuleManager {
	private final Map<String, CinderModule> byId = new HashMap<>();
	private final List<CinderModule> ordered = new ArrayList<>();
	// Created once so per-frame callers can read it without allocating.
	private final List<CinderModule> view = Collections.unmodifiableList(ordered);

	public void register(CinderModule module) {
		if (byId.putIfAbsent(module.id(), module) != null) {
			throw new IllegalArgumentException("Duplicate module id: " + module.id());
		}
		ordered.add(module);
	}

	public Optional<CinderModule> get(String id) {
		return Optional.ofNullable(byId.get(id));
	}

	/** Live read-only view in registration order. Prefer indexed loops on the render path. */
	public List<CinderModule> all() {
		return view;
	}

	public void toggle(String id) {
		CinderModule module = byId.get(id);
		if (module == null) {
			throw new IllegalArgumentException("Unknown module id: " + id);
		}
		module.setEnabled(!module.isEnabled());
	}
}
