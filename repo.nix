{
  name = "knowwhentoholdem";
  description = "Texas Hold'em trainer: read your hand and rate starting hands, fast.";

  language = "rust";

  github = {
    codeowners = [ "@Fomiller" ];
    publishImage = false;
    publishChart = false;
  };

  service = {
    binary = "server";
    port = 8080;
  };

  argocd = {
    environment = "dev";
  };
}
