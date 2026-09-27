use chrono::{SecondsFormat, Utc};

fn main() {
    let build_datetime = Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true);

    println!("cargo:rustc-env=BUILD_DATETIME={build_datetime}");

    if cfg!(debug_assertions) {
        let database_url =
            option_env!("DATABASE_URL").unwrap_or_else(|| "postgres://bofe:bofe@127.0.0.1:5432/bofe_dev");

        println!("cargo:rustc-env=DATABASE_URL={database_url}");
    }
}
