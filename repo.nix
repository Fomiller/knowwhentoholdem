{
  name = "knowwhentoholdem";
  description = "Texas Hold'em trainer: read your hand and rate starting hands, fast.";

  language = "rust";

  github = {
    codeowners = [ "@Fomiller" ];
    publishImage = true;
    publishChart = true;
  };

  service = {
    binary = "server";
    port = 8080;
  };

  # The image also carries the wasm client, so the Dockerfile is written by hand.
  unmanaged = [ "Dockerfile" ];

  infra = {
    dopplerProject = "knowwhentoholdem";
    ownerEmail = "forrestmillerj@gmail.com";
  };

  argocd = {
    environment = "dev";
  };
}
