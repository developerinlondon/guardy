init:
	curl -fsSL https://moonrepo.dev/install/proto.sh | bash -s -- --yes --no-profile
	export PATH="$$HOME/.proto/bin:$$PATH" && proto use
	cargo install cargo-examples

init-ci:
	# Non-interactive version for CI/CD
	PROTO_AUTO_INSTALL=true PROTO_LOG=off curl -fsSL https://moonrepo.dev/install/proto.sh | bash -s -- --yes --no-profile
	export PATH="$$HOME/.proto/bin:$$PATH" && proto use
	cargo install cargo-examples

.PHONY: init init-ci