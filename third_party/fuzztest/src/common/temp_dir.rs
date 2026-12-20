// From third_party/fuzztest/src/common/temp_dir.cc, third_party/fuzztest/src/common/temp_dir.h

use crate::imports::{
    construct_with_file_and_error_tag, construct_with_file_and_failure_msg, getenv, message, mkdtemp, shl, str_cat,
};
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::strings::string_view::null_safe_string_view;
use crate::lib::filesystem::{div, is_directory_path, path, remove_all, temp_directory_path};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::system_error::error_code;

/// A helper class for creating a temporary directory. Removes the directory
/// when it goes out of scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TempDir {
    pub path: path,
}

impl TempDir {
    pub unsafe fn construct(this: *mut Self, custom_prefix: string_view) {
        (*this).path = path::new();
        rt::scoped!(path, temp_root = path::new());
        path::assign_2::<string_view>(&raw mut temp_root, &null_safe_string_view(getenv(c"TEST_TMPDIR".as_ptr())));
        if path::empty(&raw const temp_root) {
            let mut error = error_code::new();
            {
                rt::temp!(t, path);
                temp_directory_path(t.p(), &raw mut error);
                path::assign_move(&raw mut temp_root, t.live());
            }
            {
                rt::temp!(t, LogMessageFatal);
                rt::temp!(t_2, string);
                if !!error.to_bool() {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/common/temp_dir.cc".as_ptr(),
                        21,
                        c"!error".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(shl(
                        LogMessage::shl_i8::<45>(
                            LogMessage::internal_stream(t.live() as *mut LogMessage),
                            rt::literal(b"Failed to get the root temp directory path: \0"),
                        ),
                        {
                            message(t_2.p(), &raw const error);
                            t_2.live()
                        },
                    ));
                }
            }
        }
        let prefix: string_view = if custom_prefix.empty() { string_view::of(c"temp_dir") } else { custom_prefix };
        let mut path_template = rt::room!(path);
        {
            let mut t = rt::room!(AlphaNum);
            let mut t_2 = rt::room!(AlphaNum);
            rt::temp!(t_3, string);
            rt::temp!(t_4, path);
            str_cat(
                t_3.p(),
                {
                    t = AlphaNum::from_string_view(prefix);
                    &raw const t
                },
                {
                    t_2 = AlphaNum::new(c"_XXXXXX".as_ptr());
                    &raw const t_2
                },
            );
            *t_4.p() = path::from_string(t_3.live());
            div(&raw mut path_template, &raw const temp_root, t_4.live());
        }
        let _path_template = rt::guard(&raw mut path_template);
        {
            rt::temp!(t, string);
            path::string(t.p(), &raw const path_template);
            path::assign_2::<*mut i8>(&raw mut (*this).path, &mkdtemp(string::data_mut(t.live())));
        }
        {
            rt::temp!(t, LogMessageFatal);
            if !is_directory_path(&raw const (*this).path) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/common/temp_dir.cc".as_ptr(),
                    31,
                    c"std::filesystem::is_directory(path_)".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
            }
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        let mut error = error_code::new();
        remove_all(&raw const (*this).path, &raw mut error);
        // TODO(b/432413085): Convert to FUZZTEST_CHECK once the bug is fixed.
        {
            rt::temp!(t, LogMessage);
            rt::temp!(t_2, string);
            if error.to_bool() {
                construct_with_file_and_error_tag(
                    t.p(),
                    c"../../third_party/fuzztest/src/common/temp_dir.cc".as_ptr(),
                    38,
                );
                rt::zeroed!(Voidify).and(shl(
                    LogMessage::shl_i8::<3>(
                        LogMessage::shl_v_path(
                            LogMessage::shl_i8::<34>(
                                LogMessage::internal_stream(t.live()),
                                rt::literal(b"Unable to clean up temporary dir \0"),
                            ),
                            &raw const (*this).path,
                        ),
                        rt::literal(b": \0"),
                    ),
                    {
                        message(t_2.p(), &raw const error);
                        t_2.live()
                    },
                ));
            }
        }
        path::destroy(&raw mut (*this).path);
    }
}
