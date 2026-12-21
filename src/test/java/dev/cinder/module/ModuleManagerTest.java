package dev.cinder.module;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.List;
import org.junit.jupiter.api.Test;

class ModuleManagerTest {
	private static final class CountingModule extends CinderModule {
		int enableCalls;
		int disableCalls;

		CountingModule(String id) {
			super(id, id);
		}

		@Override
		protected void onEnable() {
			enableCalls++;
		}

		@Override
		protected void onDisable() {
			disableCalls++;
		}
	}

	@Test
	void registerRejectsDuplicateId() {
		ModuleManager manager = new ModuleManager();
		manager.register(new CountingModule("fps"));
		assertThrows(IllegalArgumentException.class, () -> manager.register(new CountingModule("fps")));
	}

	@Test
	void toggleFlipsEnabledAndCallsHooks() {
		ModuleManager manager = new ModuleManager();
		CountingModule module = new CountingModule("fps");
		manager.register(module);

		manager.toggle("fps");
		assertTrue(module.isEnabled());
		assertEquals(1, module.enableCalls);
		assertEquals(0, module.disableCalls);

		manager.toggle("fps");
		assertFalse(module.isEnabled());
		assertEquals(1, module.enableCalls);
		assertEquals(1, module.disableCalls);
	}

	@Test
	void setEnabledToSameValueDoesNotCallHooks() {
		CountingModule module = new CountingModule("fps");
		module.setEnabled(false);
		assertEquals(0, module.disableCalls);

		module.setEnabled(true);
		module.setEnabled(true);
		assertEquals(1, module.enableCalls);
	}

	@Test
	void allKeepsRegistrationOrder() {
		ModuleManager manager = new ModuleManager();
		CountingModule a = new CountingModule("a");
		CountingModule b = new CountingModule("b");
		CountingModule c = new CountingModule("c");
		manager.register(b);
		manager.register(a);
		manager.register(c);
		assertEquals(List.of(b, a, c), manager.all());
	}

	@Test
	void toggleUnknownIdThrows() {
		assertThrows(IllegalArgumentException.class, () -> new ModuleManager().toggle("missing"));
	}
}
