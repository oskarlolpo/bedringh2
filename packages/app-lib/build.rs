use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{Command, exit};
use std::{env, fs};

fn main() {
    println!("cargo::rerun-if-changed=.env");
    println!("cargo::rerun-if-changed=java/gradle");
    println!("cargo::rerun-if-changed=java/src");
    println!("cargo::rerun-if-changed=java/build.gradle.kts");
    println!("cargo::rerun-if-changed=java/settings.gradle.kts");
    println!("cargo::rerun-if-changed=java/gradle.properties");

    set_env();
    build_java_jars();
}

fn set_env() {
    for (var_name, var_value) in
        dotenvy::dotenv_iter().into_iter().flatten().flatten()
    {
        if var_name == "DATABASE_URL" {
            // The sqlx database URL is a build-time detail that should not be exposed to the crate
            continue;
        }

        println!("cargo::rustc-env={var_name}={var_value}");
    }
}

fn build_java_jars() {
    let out_dir =
        dunce::canonicalize(PathBuf::from(env::var_os("OUT_DIR").unwrap()))
            .unwrap();

    println!(
        "cargo::rustc-env=JAVA_JARS_DIR={}",
        out_dir.join("java/libs").display()
    );

    let gradle_path = fs::canonicalize(
        #[cfg(target_os = "windows")]
        "java\\gradlew.bat",
        #[cfg(not(target_os = "windows"))]
        "java/gradlew",
    )
    .unwrap();

    let gradle_dir = dunce::canonicalize("java").unwrap();
    let project_cache_dir = out_dir.join("gradle-cache");
    let mut exit_status = None;
    for attempt in 1..=2 {
        let mut build_dir_str = OsString::from("-Dorg.gradle.project.buildDir=");
        build_dir_str.push(out_dir.join("java"));
        let status = Command::new(&gradle_path)
            .arg(build_dir_str)
            .arg("--project-cache-dir")
            .arg(&project_cache_dir)
            .arg("build")
            .arg("--no-daemon")
            .arg("--no-configuration-cache")
            .arg("--console=rich")
            .env("GRADLE_OPTS", "-Xmx1024m -Xms128m")
            .env("JAVA_OPTS", "-Xmx1024m -Xms128m")
            .current_dir(&gradle_dir)
            .status()
            .expect("Failed to wait on Gradle build");
        if status.success() {
            exit_status = Some(status);
            break;
        }
        exit_status = Some(status);
        if attempt == 1 {
            println!(
                "cargo::warning=Gradle build failed ({status}), retrying once..."
            );
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    }

    let exit_status = exit_status.unwrap();
    if !exit_status.success() {
        println!("cargo::error=Gradle build failed with {exit_status}");
        exit(exit_status.code().unwrap_or(1));
    }
}
