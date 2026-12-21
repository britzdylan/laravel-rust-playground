# Deploying with Easypanel

One Docker image runs as three App services in the same Easypanel project. Postgres and Redis
run as their own services in that project, or as external hosts.

| Service     | Command override            | Domain | Storage mount   |
|-------------|-----------------------------|--------|-----------------|
| `web`       | none (migrates, then serves)| yes, port `8000` | Volume at `/app/storage` |
| `queue`     | `app queue:work`            | no     | same volume, if jobs touch files |
| `scheduler` | `app schedule:work`         | no     | none            |

## Each service

1. **Source:** this Git repository, Build Path `/`.
2. **Build:** Dockerfile, path `Dockerfile`.
3. **Environment:** paste `.env.production.example` and fill in the blanks. Use the same `APP_KEY`
   in all three services. Easypanel also passes these values to the build as build arguments,
   but the Dockerfile declares no `ARG`s, so none of them end up in the image.
4. **Deploy:** set the command override for `queue` and `scheduler`. Leave it empty for `web`.
5. **Domains (web only):** add your domain with HTTPS on, pointing at port `8000`. Traefik issues
   the certificate.

Run one `scheduler`, or every scheduled task runs once per copy. `web` and `queue` can have
more replicas. Deploy `queue` and `scheduler` whenever you deploy `web`, so they run the same build.

## Notes

- **Migrations** run each time `web` starts, before it accepts requests. Every replica runs
  `migrate` as it starts, so deploy schema changes with a single `web` replica.
- **Health checks:** use `/up`, and send the domain from `APP_URL` as the `Host` header. The app
  answers 400 to any other host.
- **Build time:** a release build takes a few minutes and uses a lot of memory. If the server
  is small, build the image in CI, push it to a registry, and use Easypanel's Docker Image source
  instead.
