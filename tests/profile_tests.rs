use outspec::error::ProfileError;
use outspec::model::Rational;
use outspec::profile::{PROFILE_SCHEMA_VERSION, Profile};
use std::path::Path;

#[test]
fn parses_checked_in_example_1080p_profile() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("profiles/example-1080p.toml");
    let profile = Profile::from_file(&path).expect("example-1080p.toml should parse cleanly");

    assert_eq!(profile.schema_version, PROFILE_SCHEMA_VERSION);
    assert_eq!(profile.name, "Example 1080p Delivery");

    let file = profile.file.as_ref().expect("file rules present");
    assert_eq!(
        file.format_tokens_any.as_deref(),
        Some(&["mp4".to_string()][..])
    );
    assert_eq!(file.min_duration_seconds, Some(1.0));
    assert_eq!(file.max_duration_seconds, Some(900.0));
    assert_eq!(file.max_size_bytes, Some(1_000_000_000));

    let video = profile.video.as_ref().expect("video rules present");
    assert!(video.required);
    assert_eq!(video.codecs_any.as_deref(), Some(&["h264".to_string()][..]));
    assert_eq!(video.widths_any.as_deref(), Some(&[1920][..]));
    assert_eq!(video.heights_any.as_deref(), Some(&[1080][..]));
    assert_eq!(
        video.frame_rates_any.as_deref(),
        Some(
            &[
                Rational::new(30000, 1001).unwrap(),
                Rational::new(25, 1).unwrap()
            ][..]
        )
    );

    let audio = profile.audio.as_ref().expect("audio rules present");
    assert!(audio.required);
    assert_eq!(audio.codecs_any.as_deref(), Some(&["aac".to_string()][..]));
    assert_eq!(audio.sample_rates_hz_any.as_deref(), Some(&[48000][..]));
    assert_eq!(audio.channels_any.as_deref(), Some(&[2][..]));
}

#[test]
fn parses_valid_file_only_profile() {
    let toml = r#"
schema_version = 1
name = "Container Only"

[file]
format_tokens_any = ["MP4", " matroska "]
max_size_bytes = 5000
"#;
    let profile = Profile::from_toml_str(toml).expect("valid file-only profile");
    let file = profile.file.expect("file rules");
    assert_eq!(
        file.format_tokens_any,
        Some(vec!["mp4".to_string(), "matroska".to_string()])
    );
    assert_eq!(file.max_size_bytes, Some(5000));
    assert!(profile.video.is_none());
    assert!(profile.audio.is_none());
}

#[test]
fn accepts_presence_only_required_video_and_audio_tables() {
    let toml = r#"
schema_version = 1
name = "Presence Only"

[video]
required = true

[audio]
required = true
"#;
    let profile = Profile::from_toml_str(toml).expect("presence-only profile should be valid");
    assert!(profile.video.expect("video").required);
    assert!(profile.audio.expect("audio").required);
}

#[test]
fn rejects_missing_and_unsupported_schema_version() {
    let missing = r#"
name = "No Version"
[file]
max_size_bytes = 100
"#;
    assert!(matches!(
        Profile::from_toml_str(missing),
        Err(ProfileError::UnsupportedSchemaVersion { found: None, .. })
    ));

    let future = r#"
schema_version = 2
name = "Future Version"
[file]
max_size_bytes = 100
"#;
    assert!(matches!(
        Profile::from_toml_str(future),
        Err(ProfileError::UnsupportedSchemaVersion { found: Some(2), .. })
    ));

    let zero = r#"
schema_version = 0
name = "Zero Version"
[file]
max_size_bytes = 100
"#;
    assert!(matches!(
        Profile::from_toml_str(zero),
        Err(ProfileError::UnsupportedSchemaVersion { found: Some(0), .. })
    ));
}

#[test]
fn rejects_missing_empty_and_whitespace_name() {
    for bad in [
        "schema_version = 1\n[file]\nmax_size_bytes = 10\n",
        "schema_version = 1\nname = \"\"\n[file]\nmax_size_bytes = 10\n",
        "schema_version = 1\nname = \"   \t  \"\n[file]\nmax_size_bytes = 10\n",
    ] {
        assert!(
            matches!(
                Profile::from_toml_str(bad),
                Err(ProfileError::Validation { .. })
            ),
            "expected validation failure for: {bad}"
        );
    }
}

#[test]
fn rejects_unknown_keys_at_root_and_nested_tables() {
    let cases = [
        "schema_version = 1\nname = \"Bad\"\nextra_key = true\n[file]\nmax_size_bytes = 10\n",
        "schema_version = 1\nname = \"Bad\"\n[file]\nmax_size_byte = 10\n",
        "schema_version = 1\nname = \"Bad\"\n[video]\nrequired = true\nwidhts_any = [1920]\n",
        "schema_version = 1\nname = \"Bad\"\n[audio]\nrequired = true\nchanels_any = [2]\n",
    ];
    for case in cases {
        assert!(
            matches!(
                Profile::from_toml_str(case),
                Err(ProfileError::Parse { .. })
            ),
            "expected strict parse rejection for unknown key: {case}"
        );
    }
}

#[test]
fn rejects_invalid_toml_types() {
    let bad = r#"
schema_version = 1
name = "Bad Types"
[video]
required = "yes"
"#;
    assert!(matches!(
        Profile::from_toml_str(bad),
        Err(ProfileError::Parse { .. })
    ));
}

#[test]
fn rejects_empty_arrays_blank_entries_and_embedded_commas() {
    let cases = [
        "schema_version = 1\nname = \"Bad\"\n[file]\nformat_tokens_any = []\n",
        "schema_version = 1\nname = \"Bad\"\n[file]\nformat_tokens_any = [\"  \"]\n",
        "schema_version = 1\nname = \"Bad\"\n[file]\nformat_tokens_any = [\"mov,mp4\"]\n",
        "schema_version = 1\nname = \"Bad\"\n[video]\nrequired = true\ncodecs_any = []\n",
        "schema_version = 1\nname = \"Bad\"\n[video]\nrequired = true\ncodecs_any = [\"\"]\n",
        "schema_version = 1\nname = \"Bad\"\n[video]\nrequired = true\nwidths_any = []\n",
        "schema_version = 1\nname = \"Bad\"\n[audio]\nrequired = true\nsample_rates_hz_any = []\n",
    ];
    for case in cases {
        assert!(
            matches!(
                Profile::from_toml_str(case),
                Err(ProfileError::Validation { .. })
            ),
            "expected validation failure for: {case}"
        );
    }
}

#[test]
fn rejects_zero_negative_and_non_finite_numeric_bounds() {
    let cases = [
        "schema_version = 1\nname = \"Bad\"\n[file]\nmax_size_bytes = 0\n",
        "schema_version = 1\nname = \"Bad\"\n[file]\nmax_size_bytes = -1\n",
        "schema_version = 1\nname = \"Bad\"\n[file]\nmin_duration_seconds = 0.0\n",
        "schema_version = 1\nname = \"Bad\"\n[file]\nmin_duration_seconds = -5.0\n",
        "schema_version = 1\nname = \"Bad\"\n[file]\nmax_duration_seconds = inf\n",
        "schema_version = 1\nname = \"Bad\"\n[file]\nmax_duration_seconds = nan\n",
        "schema_version = 1\nname = \"Bad\"\n[file]\nmin_duration_seconds = 10.0\nmax_duration_seconds = 5.0\n",
        "schema_version = 1\nname = \"Bad\"\n[video]\nrequired = true\nwidths_any = [0]\n",
        "schema_version = 1\nname = \"Bad\"\n[video]\nrequired = true\nheights_any = [-1080]\n",
        "schema_version = 1\nname = \"Bad\"\n[audio]\nrequired = true\nsample_rates_hz_any = [0]\n",
        "schema_version = 1\nname = \"Bad\"\n[audio]\nrequired = true\nchannels_any = [-2]\n",
    ];
    for case in cases {
        assert!(
            matches!(
                Profile::from_toml_str(case),
                Err(ProfileError::Validation { .. })
            ),
            "expected validation failure for: {case}"
        );
    }
}

#[test]
fn validates_exact_rational_frame_rates_and_rejects_invalid_values() {
    let r1 = Rational::parse_strict("60/2").expect("60/2 valid");
    let r2 = Rational::parse_strict("30/1").expect("30/1 valid");
    assert_eq!(r1, r2);
    assert_eq!(r1.to_string(), "30/1");

    let ntsc = Rational::parse_strict("30000/1001").expect("30000/1001 valid");
    let approx = Rational::parse_strict("2997/100").expect("2997/100 valid");
    assert_ne!(ntsc, approx);
    assert_eq!(ntsc.to_string(), "30000/1001");

    let invalid = [
        "0/0",
        "30/0",
        "0/1",
        "-24/1",
        "24/-1",
        "29.97",
        "30",
        "abc",
        "30/1/1",
        " 30/1",
        "999999999999999999999999999999/1",
    ];
    for raw in invalid {
        assert!(
            Rational::parse_strict(raw).is_err(),
            "expected rational parse failure for '{raw}'"
        );
    }
}

#[test]
fn rejects_profiles_with_no_effective_rules() {
    let cases = [
        "schema_version = 1\nname = \"Empty\"\n",
        "schema_version = 1\nname = \"Empty File\"\n[file]\n",
        "schema_version = 1\nname = \"Optional Video Only\"\n[video]\nrequired = false\n",
        "schema_version = 1\nname = \"Optional Audio Only\"\n[audio]\nrequired = false\n",
    ];
    for case in cases {
        assert!(
            matches!(
                Profile::from_toml_str(case),
                Err(ProfileError::Validation { .. })
            ),
            "expected empty/ineffective profile rejection for: {case}"
        );
    }
}
