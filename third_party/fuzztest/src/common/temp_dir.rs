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
use crate::third_party::fuzztest::src::common::logging::fuzztest_check;
use rt::{Place as _, Ptr, Text as _};

/// A helper class for creating a temporary directory. Removes the directory
/// when it goes out of scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TempDir {
    pub path: path,
}

impl TempDir {
    pub unsafe fn construct(&self, custom_prefix: string_view) {
        self.m().path = path::new();
        rt::scoped!(path, temp_root = path::new());
        temp_root.assign_2(Ptr::to(&mut null_safe_string_view(Ptr::new(getenv(c"TEST_TMPDIR".as_ptr())))));
        if temp_root.empty() {
            let mut error = error_code::new();
            {
                rt::object!(path, t = temp_directory_path(error.p()));
                temp_root.assign_move(t);
            }
            if !!error.to_bool() {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/common/temp_dir.cc".as_ptr(),
                    21,
                    c"!error".as_ptr(),
                );
                rt::temp!(t_2, string);
                rt::zeroed!(Voidify).and(Ptr::new(shl(
                    t.live()
                        .internal_stream()
                        .shl_i8::<45>(Ptr::new(rt::literal(b"Failed to get the root temp directory path: \0")))
                        .raw(),
                    ({
                        message(t_2.p().raw(), error.p().raw());
                        t_2.live()
                    })
                    .raw(),
                )));
            }
        }
        let prefix: string_view = if custom_prefix.empty() { string_view::of(c"temp_dir") } else { custom_prefix };
        let mut path_template = rt::room!(path);
        {
            let mut t = AlphaNum::from_string_view(prefix);
            let mut t_2 = AlphaNum::new(c"_XXXXXX".p());
            rt::temp!(t_3, string);
            str_cat(t_3.p().raw(), t.p().raw(), t_2.p().raw());
            rt::scoped!(path, t_4 = path::from_string(t_3.live()));
            div(path_template.p(), temp_root.p(), t_4.p());
        }
        let _path_template = rt::guard(path_template.p());
        {
            rt::object!(string, t = path_template.string());
            self.path.assign_2::<Ptr<i8>>(Ptr::to(&mut Ptr::new(mkdtemp(t.data_mut().raw()))));
        }
        fuzztest_check!(
            is_directory_path(self.path.p()),
            c"../../third_party/fuzztest/src/common/temp_dir.cc",
            31,
            c"std::filesystem::is_directory(path_)"
        );
    }

    pub unsafe fn destroy(&self) {
        let mut error = error_code::new();
        remove_all(self.path.p(), error.p());
        // TODO(b/432413085): Convert to FUZZTEST_CHECK once the bug is fixed.
        if error.to_bool() {
            rt::temp!(t, LogMessage);
            construct_with_file_and_error_tag(
                t.p().raw(),
                c"../../third_party/fuzztest/src/common/temp_dir.cc".as_ptr(),
                38,
            );
            rt::temp!(t_2, string);
            rt::zeroed!(Voidify).and(Ptr::new(shl(
                t.live()
                    .internal_stream()
                    .shl_i8::<34>(Ptr::new(rt::literal(b"Unable to clean up temporary dir \0")))
                    .shl_value_path(self.path.p())
                    .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                    .raw(),
                ({
                    message(t_2.p().raw(), error.p().raw());
                    t_2.live()
                })
                .raw(),
            )));
        }
        self.path.destroy();
    }
}
