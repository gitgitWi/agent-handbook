---
name: dev-container-k8s
description: Activate locally when implementing or reviewing Dockerfiles, container builds, compose files, Kubernetes manifests, image workflows, or deployment configuration. Companion skill for stack-specific deploy slices.
companion: true
---

# dev-container-k8s

## 1. Architecture & Folder Conventions

- Dockerfiles, Kubernetes manifests, compose files, image build workflows, and rollout configuration are deploy-config blast-radius work. Put them in their own slice unless they are inseparable from the product change.
- State the ship order explicitly: build, publish, deploy, migrate, rollback. Do not imply that a successful local build means production is safe.
- Preserve the existing file layout and environment naming unless the approved plan changes them.
- Keep environment-specific values outside shared base manifests where the repository already uses overlays, Helm values, or environment files.

## 2. Implementation & Code Style

- Zero secrets in Dockerfile, compose file, manifest, ConfigMap, workflow, or committed `.env` example beyond a clearly marked placeholder. Reference the secret store by name.
- Do not print secret values in build logs or command output.
- Preserve base image, build stages, runtime user, exposed ports, health checks, and entrypoint unless the plan explicitly changes them.
- Pin external base images and actions according to the repository's existing supply-chain policy. Do not introduce floating tags where the project pins versions or digests.
- Keep build context small and deterministic. Do not copy the whole repository when a narrower path is enough.

## 3. Delivery & Verification

Minimum gates when deploy config changes:

```text
image build       docker build <context> → exit 0
compose validate  docker compose config -q → exit 0 when compose files changed
manifest validate kubectl apply --dry-run=client -f <manifest> → exit 0 when manifests changed
```

Never push an image, apply to a cluster, mutate cloud resources, or trigger a production deployment workflow from an agent verification gate. Record the exact command a human or approved pipeline must run next.

## Human Reference

For people, not for agents to recite.

- [Dockerfile Best Practices](https://docs.docker.com/build/building/best-practices/)
- [Kubernetes Configuration Overview](https://kubernetes.io/docs/concepts/configuration/overview/)
