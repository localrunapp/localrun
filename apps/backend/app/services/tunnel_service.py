"""
Tunnel Service - Service Locator for Tunnel Drivers

Resolves the appropriate tunnel driver based on provider and protocol.
"""

import asyncio
import logging
from typing import Any

import docker

from app.enums import TunnelProvider, TunnelProtocol
from app.enums.service import ServiceStatus

logger = logging.getLogger(__name__)


class TunnelService:
    """Service Locator for tunnel drivers"""

    @staticmethod
    def resolve(provider: TunnelProvider, protocol: TunnelProtocol) -> Any:
        """
        Resolve and return the appropriate tunnel driver.

        Args:
            provider: TunnelProvider enum (CLOUDFLARE, NGROK, PINGGY)
            protocol: TunnelProtocol enum (HTTP, HTTPS, TCP, UDP)

        Returns:
            Instance of the appropriate driver

        Raises:
            ValueError: If provider/protocol combination is not supported

        Example:
            >>> driver = TunnelService.resolve(TunnelProvider.CLOUDFLARE, TunnelProtocol.TCP)
            >>> tunnel_info = await driver.start_tunnel(config)
        """
        logger.debug(f"Resolving driver for {provider.value} + {protocol.value}")

        # Cloudflare drivers
        if provider == TunnelProvider.CLOUDFLARE:
            from app.integrations.cloudflare.tunnel_driver import CloudflaredHTTPDriver
            return CloudflaredHTTPDriver()

        # Ngrok drivers
        elif provider == TunnelProvider.NGROK:
            from app.integrations.ngrok.http_driver import NgrokHTTPDriver
            return NgrokHTTPDriver()

        # Pinggy drivers
        elif provider == TunnelProvider.PINGGY:
            from app.integrations.pinggy.pinggy_driver import PinggyDriver
            return PinggyDriver()

        # Unsupported combination
        raise ValueError(
            f"No driver available for provider '{provider.value}' with protocol '{protocol.value}'"
        )

    @staticmethod
    def get_supported_combinations() -> dict:
        """
        Get all supported provider/protocol combinations.

        Returns:
            Dict mapping providers to their supported protocols
        """
        return {
            TunnelProvider.CLOUDFLARE: [
                TunnelProtocol.HTTP,
                TunnelProtocol.HTTPS,
                TunnelProtocol.TCP,
            ],
            TunnelProvider.NGROK: [
                TunnelProtocol.HTTP,
                TunnelProtocol.HTTPS,
                TunnelProtocol.TCP,
            ],
            TunnelProvider.PINGGY: [
                TunnelProtocol.HTTP,
                TunnelProtocol.HTTPS,
                TunnelProtocol.TCP,
            ],
        }

    @staticmethod
    def is_supported(provider: TunnelProvider, protocol: TunnelProtocol) -> bool:
        """
        Check if a provider/protocol combination is supported.

        Args:
            provider: TunnelProvider enum
            protocol: TunnelProtocol enum

        Returns:
            True if supported, False otherwise
        """
        supported = TunnelService.get_supported_combinations()
        return provider in supported and protocol in supported[provider]


    async def start_quick_tunnel(self, service: Any, db: Any = None) -> tuple[str, str]:
        """Start a quick tunnel for the given service."""
        from core.tunnel_driver import TunnelConfig

        provider = self._get_provider_enum(service.provider_key)
        protocol = self._get_protocol_enum(service.protocol)
        
        driver = self.resolve(provider, protocol)
        
        config = TunnelConfig(
            port=service.port,
            protocol=service.protocol,
            host=service.host or "localhost",
            service_id=str(service.id),  # Add service ID for container labeling
            password=service.tunnel_password,
            healthcheck_enabled=service.healthcheck_enabled,
            healthcheck_path=service.healthcheck_path,
            healthcheck_timeout=service.healthcheck_timeout,
            healthcheck_expected_status=service.healthcheck_expected_status,
        )
        
        info = await driver.create_tunnel(config)
        return info.public_url, info.process_id

    async def start_named_tunnel(self, service: Any, db: Any = None) -> tuple[str, str]:
        """Start a named tunnel for the given service."""
        from core.tunnel_driver import TunnelConfig

        provider = self._get_provider_enum(service.provider_key)
        protocol = self._get_protocol_enum(service.protocol)
        
        driver = self.resolve(provider, protocol)
        
        config = TunnelConfig(
            port=service.port,
            protocol=service.protocol,
            host=service.host or "localhost",
            domain=service.domain,
            subdomain=service.subdomain,
            service_id=str(service.id),
            password=service.tunnel_password,
            healthcheck_enabled=service.healthcheck_enabled,
            healthcheck_path=service.healthcheck_path,
            healthcheck_timeout=service.healthcheck_timeout,
            healthcheck_expected_status=service.healthcheck_expected_status,
        )
        
        info = await driver.create_tunnel(config)
        return info.public_url, info.process_id

    async def stop_quick_tunnel(self, service: Any) -> bool:
        """Stop a quick tunnel."""
        provider = self._get_provider_enum(service.provider_key)
        protocol = self._get_protocol_enum(service.protocol)
        
        driver = self.resolve(provider, protocol)
        return await driver.stop_tunnel(service.port, service_id=str(service.id))


    async def stop_named_tunnel(self, service: Any, db: Any = None) -> bool:
        """Stop a named tunnel."""
        provider = self._get_provider_enum(service.provider_key)
        protocol = self._get_protocol_enum(service.protocol)
        
        driver = self.resolve(provider, protocol)
        return await driver.stop_tunnel(service.port)

    async def sync_service_states(self, services: list, repo: Any) -> dict:
        """
        Align the status of quick services with the tunnel containers that are running.

        Named services share one container, so its state says nothing about each of them.
        """
        try:
            running = await asyncio.to_thread(self._running_tunnels)
        except docker.errors.DockerException as exc:
            logger.warning(f"Service states not synced, Docker is unreachable: {exc}")
            return {"message": "Docker is unreachable, nothing was synced", "results": []}

        results = []
        for service in services:
            if not service.is_quick_service:
                continue
            is_running = (service.provider_key.lower(), service.port) in running
            old_status = service.status
            if is_running == (old_status == ServiceStatus.RUNNING.value):
                continue
            new_status = ServiceStatus.RUNNING if is_running else ServiceStatus.STOPPED
            repo.update_status(service, new_status)
            results.append(
                {
                    "id": str(service.id),
                    "name": service.name,
                    "old_status": old_status,
                    "new_status": new_status.value,
                    "synced": True,
                }
            )
        return {"message": f"Sync completed: {len(results)} changes", "results": results}

    @staticmethod
    def _running_tunnels() -> set[tuple[str, int]]:
        """Provider and port of every running tunnel container, read from its labels."""
        containers = docker.from_env().containers.list(filters={"label": "tunnel-provider"})
        return {
            (container.labels["tunnel-provider"], int(container.labels["tunnel-port"]))
            for container in containers
            if container.labels.get("tunnel-port", "").isdigit()
        }

    async def get_diagnostics(self, services: list, repo: Any) -> dict:
        """Get diagnostics for tunnel system."""
        # Simple diagnostics for now, aggregating from drivers if needed
        # Assuming cloudflare is main provider for now
        from app.integrations.cloudflare.tunnel_driver import CloudflaredHTTPDriver
        driver = CloudflaredHTTPDriver()
        return driver.get_provider_info()

    # Helpers
    def _get_provider_enum(self, key: str) -> TunnelProvider:
        key = key.lower()
        if key == "cloudflare": return TunnelProvider.CLOUDFLARE
        if key == "ngrok": return TunnelProvider.NGROK
        if key == "pinggy": return TunnelProvider.PINGGY
        raise ValueError(f"Unknown provider key: {key}")

    def _get_protocol_enum(self, key: str) -> TunnelProtocol:
        key = key.lower()
        if key in ["http", "https"]: return TunnelProtocol.HTTP
        if key == "tcp": return TunnelProtocol.TCP
        if key == "udp": return TunnelProtocol.UDP
        if key == "ssh": return TunnelProtocol.SSH
        raise ValueError(f"Unknown protocol key: {key}")

# Singleton instance
tunnel_service = TunnelService()
