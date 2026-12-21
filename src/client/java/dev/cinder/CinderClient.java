package dev.cinder;

import net.fabricmc.api.ClientModInitializer;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public final class CinderClient implements ClientModInitializer {
	public static final Logger LOGGER = LoggerFactory.getLogger(Cinder.MOD_ID);

	@Override
	public void onInitializeClient() {
		LOGGER.info("Cinder client loaded");
	}
}
