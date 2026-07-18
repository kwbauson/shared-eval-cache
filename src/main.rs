use clap::{Parser, ValueEnum};
use indoc::formatdoc;
use json::JsonValue;
use redis::{self, Commands};
use std::{
    ffi::OsStr,
    process::{Command, Stdio},
};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    #[arg(long, default_values = ["http://localhost:9180"])]
    substituters: Vec<String>,
    #[arg(
        long,
        default_value = "redis+unix:///run/redis-shared-eval-cache/redis.sock"
    )]
    redis_url: String,

    #[arg()]
    command: NixCommand,
    #[arg()]
    installable: String,

    #[arg(trailing_var_arg = true)]
    nix_args: Vec<String>,
}

#[derive(ValueEnum, Clone, Debug)]
enum NixCommand {
    Build,
    Shell,
    Run,
}

fn nix_stdout(args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> String {
    let output = Command::new("nix")
        .args(args)
        .stderr(Stdio::inherit())
        .output()
        .expect("error running nix");
    if output.status.code().unwrap_or(1) != 0 {
        panic!("nix had non-zero exit code");
    }
    String::from_utf8(output.stdout).unwrap()
}

fn nix_json(args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> JsonValue {
    json::parse(nix_stdout(args).as_str()).expect("failed to parse nix json output")
}

fn get_cached(redis_url: String, key: String) -> Option<JsonValue> {
    let mut client = redis::Client::open(redis_url).ok()?;
    let key_string: String = client.get(key).ok()?;
    json::parse(key_string.as_str()).ok()
}

fn main() {
    let cli = Cli::parse();

    println!("{:#?}", cli);

    let (flake, attr_path) = cli
        .installable
        .split_once("#")
        .expect("invalid installable");
    let metadata = nix_json(["flake", "metadata", "--json", flake]);
    let store_flake_path = metadata["path"].as_str().unwrap();
    let store_flake_nar_hash = metadata["locked"]["narHash"].as_str().unwrap();
    let cache_key = format!("{store_flake_path}#{attr_path}");

    println!("{}", cache_key);
    let cached = get_cached(cli.redis_url, cache_key).unwrap_or(JsonValue::Null);
    println!("{}", cached);

    let nix_expr = formatdoc! {"
        let
          flakeRef = \"{store_flake_path}?narHash={store_flake_nar_hash}\";
          flake = builtins.getFlake flakeRef;
          pkg = flake.{attr_path};
        in
        {{
          pkgOutPath = pkg.outPath;
          mainProgram = pkg.meta.mainProgram or null;
        }}
    "};
    print!("{}", nix_expr);

    let eval_json = nix_json(["eval", "--json", "--expr", nix_expr.as_str()]);
    let pkg_out_path = eval_json["pkgOutPath"].as_str().unwrap();
    nix_stdout(["build", "--no-link", pkg_out_path]);
    println!("{}", eval_json);
}
