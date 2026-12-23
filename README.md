# Laravel for Rust SaaS starter

A starting point for a SaaS product, built with [Laravel for Rust](https://laravel.com/rust/docs), Inertia, React,
TypeScript and Tailwind CSS.

It has sign-up, sign-in, email verification, password reset, a JSON API for the same, and translations. The rest of
the plan is in the [tracking issue](https://github.com/britzdylan/laravel-rust-saas-starter/issues/2).

## Requirements

- [rustup](https://rustup.rs). `rust-toolchain.toml` selects the Rust version.
- A C and C++ compiler, CMake and make.
- Node.js 22.18 or later in version 22, 24.11 or later in version 24, or 26 or later.
- Docker with Docker Compose.

On Debian or Ubuntu, this command installs the compilers and CMake:

```bash
sudo apt-get install -y build-essential cmake
```

On macOS:

```bash
xcode-select --install
brew install cmake
```

## Set up

Do these steps once, in the folder of the project.

1. Get the code.

    ```bash
    git clone https://github.com/britzdylan/laravel-rust-saas-starter.git
    cd laravel-rust-saas-starter
    ```

2. Install the Rust version and the Node packages.

    ```bash
    rustup toolchain install
    npm ci
    ```

3. Make your settings file and its application key.

    ```bash
    cp .env.example .env
    cargo run -- key:generate
    ```

    The first build takes a few minutes.

4. Start Postgres and Mailpit. The command uses `sudo`.

    ```bash
    npm run services:up
    ```

5. Make the tables and the test account.

    ```bash
    cargo run -- migrate
    cargo run -- db:seed
    ```

## Run

```bash
npm run dev
```

This starts the web server, the queue worker and Vite. Open <http://localhost:8000>.

| What         | Where                            |
| ------------ | -------------------------------- |
| Application  | <http://localhost:8000>          |
| Email inbox  | <http://localhost:8025>          |
| Postgres     | `127.0.0.1:5432`, database `laravel`, user `postgres`, no password |

The test account is verified:

- Email: `test@example.com`
- Password: `password`

The application sends no email outside your computer. Mailpit keeps each email, so you can open the links.

To erase the database and make the test account again:

```bash
cargo run -- migrate:fresh --seed
```

To stop the services:

```bash
npm run services:down
```

## Settings

`.env.example` lists the settings.

- `APP_NAME` is the name of your product. Pages, page titles, emails and the sender name use it.
- `APP_LOCALE` is the default language. See the translation rules in [`AGENTS.md`](AGENTS.md#translations).
- If port 5432 is not free, set `POSTGRES_PORT` and put the same port in `DATABASE_URL`.

## Checks

CI is off while the product is in early development, so run the checks on your computer. The services must run for the
tests. The tests use numbered copies of the database, so your data stays.

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
npm run build
npm run test:e2e
```

### Browser test

A test in [`e2e/`](e2e) signs up in a real browser, reads the emails from Mailpit, signs in and resets the password.
Install the browser once:

```bash
npx playwright install --with-deps chromium
```

Start the services, then run the test:

```bash
npm run test:e2e
```

The command builds the app and runs it with a queue worker on port 8100. Each run makes one new account in your
database.

## Run an issue with agents

With [Claude Code](https://claude.com/claude-code), one command takes a GitHub issue to a pull request:

```bash
npm run issue -- 11
```

[`docs/agent-loop.md`](docs/agent-loop.md) explains the agents and the steps.

## Project notes and deployment

- [`AGENTS.md`](AGENTS.md) has the folder layout and the conventions.
- [`DEPLOY.md`](DEPLOY.md) explains a deployment with Easypanel.

## License

[MIT](LICENSE.md)
