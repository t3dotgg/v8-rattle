// From third_party/fuzztest/src/common/temp_dir.cc, third_party/fuzztest/src/common/temp_dir.h

use crate::imports::{StrCat, ctor_i8_ptr_i32_ErrorTag, ctor_i8_ptr_i32_i8_ptr, getenv, message, mkdtemp, op_shl};
use crate::lib::__filesystem::operations::{is_directory, remove_all, temp_directory_path};
use crate::lib::__filesystem::path::{op_div, path};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__system_error::error_code::error_code;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::strings::string_view::NullSafeStringView;

impl TempDir {
    pub unsafe fn ctor(this: *mut Self, custom_prefix: basic_string_view<i8, char_traits_i8>) {
        path::ctor(&raw mut (*this).path_);
        rt::local!(temp_root, path);
        path::ctor(temp_root);
        let _temp_root = rt::guard(temp_root);
        path::op_assign_string_view(temp_root, &NullSafeStringView(getenv(c"TEST_TMPDIR".as_ptr())));
        if path::empty(temp_root) {
            let mut error = error_code::new();
            {
                rt::temp!(t_1, path);
                temp_directory_path(t_1.p(), &raw mut error);
                path::op_assign(temp_root, t_1.live());
            }
            {
                rt::temp!(t_2, LogMessageFatal);
                rt::temp!(t_3, basic_string<i8>);
                if error.to_bool() {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/common/temp_dir.cc".as_ptr(),
                        21,
                        c"!error".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                        LogMessage::op_shl_i8_array_ref::<45>(
                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                            c"Failed to get the root temp directory path: ".as_ptr() as *const [i8; 45],
                        ),
                        {
                            message(t_3.p(), &raw const error);
                            t_3.live()
                        },
                    ));
                }
            }
        }
        let prefix: basic_string_view<i8, char_traits_i8> = if custom_prefix.empty() {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"temp_dir".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            }
        } else {
            custom_prefix
        };
        let mut path_template = rt::room!(path);
        {
            let mut t_6 = rt::room!(AlphaNum);
            let mut t_7 = rt::room!(AlphaNum);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, path);
            path::ctor_string_ref(
                t_4.p(),
                {
                    StrCat(
                        t_5.p(),
                        {
                            t_6 = AlphaNum::new_string_view(prefix);
                            &raw const t_6
                        },
                        {
                            t_7 = AlphaNum::new(c"_XXXXXX".as_ptr());
                            &raw const t_7
                        },
                    );
                    t_5.live()
                },
                path::auto_format,
            );
            op_div(&raw mut path_template, temp_root, t_4.live());
        }
        let _path_template = rt::guard(&raw mut path_template);
        {
            rt::temp!(t_8, basic_string<i8>);
            path::string(t_8.p(), &raw const path_template);
            path::op_assign_i8_ptr(&raw mut (*this).path_, &mkdtemp(<basic_string<i8>>::__Cr_data_2ff9e(t_8.live())));
        }
        {
            rt::temp!(t_9, LogMessageFatal);
            if !is_directory(&raw const (*this).path_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_9.p(),
                    c"../../third_party/fuzztest/src/common/temp_dir.cc".as_ptr(),
                    31,
                    c"std::filesystem::is_directory(path_)".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_9.live() as *mut LogMessage));
            }
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        let mut error = error_code::new();
        remove_all(&raw const (*this).path_, &raw mut error);
        // TODO(b/432413085): Convert to FUZZTEST_CHECK once the bug is fixed.
        {
            rt::temp!(t_1, LogMessage);
            rt::temp!(t_2, basic_string<i8>);
            if error.to_bool() {
                ctor_i8_ptr_i32_ErrorTag(t_1.p(), c"../../third_party/fuzztest/src/common/temp_dir.cc".as_ptr(), 38);
                rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                    LogMessage::op_shl_i8_array_ref::<3>(
                        LogMessage::op_shl_path(
                            LogMessage::op_shl_i8_array_ref::<34>(
                                LogMessage::InternalStream(t_1.live()),
                                c"Unable to clean up temporary dir ".as_ptr() as *const [i8; 34],
                            ),
                            &raw const (*this).path_,
                        ),
                        c": ".as_ptr() as *const [i8; 3],
                    ),
                    {
                        message(t_2.p(), &raw const error);
                        t_2.live()
                    },
                ));
            }
        }
        path::dtor(&raw mut (*this).path_);
    }
}

/// A helper class for creating a temporary directory. Removes the directory
/// when it goes out of scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TempDir {
    pub path_: path,
}
