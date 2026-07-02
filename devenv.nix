{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

{
  # https://devenv.sh/basics/
  # env.GREET = "devenv";

  # https://devenv.sh/packages/
  # packages = [ pkgs.git ];
  packages = with pkgs; [
    # Must have packages:
    git
    bacon
    cargo-nextest
    # Other Rust related packages are installed via the `languages` option.

    # Use llama-cpp. I have an Nvidia GPU, so I enabled CUDA support.
    # This is optional, but recomended
    # (llama-cpp.override {
    #   cudaSupport = true;
    # })

    # Otherwise use the llama-cpp-vulkan package.
    # llama-cpp-vulkan

    # llama-swap

    # For RAG:
    qdrant

    # Extras
    # opencode
    # helix
    # zed-editor
    # gitui
  ];

  # https://devenv.sh/languages/
  # languages.rust.enable = true;
  languages = {
    rust = {
      enable = true;
      channel = "stable";
    };
  };

  # https://devenv.sh/processes/
  # processes.dev.exec = "${lib.getExe pkgs.watchexec} -n -- ls -la";

  # https://devenv.sh/services/
  # services.postgres.enable = true;

  # https://devenv.sh/scripts/
  # scripts.hello.exec = ''
  #   echo hello from $GREET
  # '';

  # https://devenv.sh/basics/
  # enterShell = ''
  #   hello         # Run scripts directly
  #   git --version # Use packages
  # '';
  enterShell = ''
    printf "+===============================+"
    printf "| AI-AGENT \"Enterprise\" NX-01 |"
    printf "+===============================+"
  '';

  # https://devenv.sh/tasks/
  # tasks = {
  #   "myproj:setup".exec = "mytool build";
  #   "devenv:enterShell".after = [ "myproj:setup" ];
  # };

  # https://devenv.sh/tests/
  # enterTest = ''
  #   echo "Running tests"
  #   git --version | grep --color=auto "${pkgs.git.version}"
  # '';

  # https://devenv.sh/git-hooks/
  # git-hooks.hooks.shellcheck.enable = true;

  # See full reference at https://devenv.sh/reference/options/
}
