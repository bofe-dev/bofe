use time::Timestamp;

fn main() {
    let build_timestamp = Timestamp::now().as_nanoseconds();

    println!("cargo:rustc-env=BUILD_TIMESTAMP={build_timestamp}");

    if cfg!(debug_assertions) {
        let database_url =
            option_env!("DATABASE_URL").unwrap_or_else(|| "postgres://bofe:bofe@127.0.0.1:5432/bofe_dev");

        println!("cargo:rustc-env=DATABASE_URL={database_url}");
    }
}
