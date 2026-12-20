// From third_party/fuzztest/src/fuzztest/internal/status.cc

use crate::imports::StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_99a9d;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::third_party::abseil_cpp::absl::status::status::Status;

pub unsafe fn SetMessage(ret: *mut Status, status: *const Status, message: basic_string_view<i8, char_traits_i8>) {
    *ret = Status::new_StatusCode_string_view_SourceLocation(
        Status::code(status),
        message,
        SourceLocation::current(
            rt::zeroed!(SourceLocation_PrivateTag),
            9,
            c"../../third_party/fuzztest/src/fuzztest/internal/status.cc".as_ptr(),
        ),
    );
    let _result = rt::guard(ret);
    Status::ForEachPayload(
        status,
        absl_FunctionRef_fn_99a9d::absl_new_Lambda_void_Lambda_ref_111_80b72(&mut SetMessage_Lambda { result: ret }),
    );
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetMessage_Lambda {
    pub result: *mut Status,
}

impl SetMessage_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type_url: basic_string_view<i8, char_traits_i8>, payload: *const Cord) {
        {
            rt::temp!(t_1, Cord);
            Status::SetPayload((*this).result, type_url, {
                Cord::ctor(t_1.p(), payload);
                t_1.live()
            });
        }
    }
}

/// Prefix status error message with `prefix`, if `status` is not OK.
pub unsafe fn Prefix(ret: *mut Status, status: *const Status, prefix: basic_string_view<i8, char_traits_i8>) {
    if Status::ok(status) || prefix.empty() {
        *ret = Status::absl_new_Status_ref_6cf16(status);
        return;
    }
    {
        let mut t_2 = rt::room!(AlphaNum);
        let mut t_3 = rt::room!(AlphaNum);
        let mut t_4 = rt::room!(AlphaNum);
        rt::temp!(t_1, basic_string<i8>);
        StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
            t_1.p(),
            {
                t_2 = AlphaNum::new_string_view(prefix);
                &raw const t_2
            },
            {
                t_3 = AlphaNum::new(c" >> ".as_ptr());
                &raw const t_3
            },
            {
                t_4 = AlphaNum::new_string_view(Status::message(status));
                &raw const t_4
            },
        );
        SetMessage(ret, status, <basic_string<i8>>::to_string_view(t_1.live()));
    }
}

/// Postfix status error message with `postfix`, if `status` is not OK.
pub unsafe fn Postfix(ret: *mut Status, status: *const Status, postfix: basic_string_view<i8, char_traits_i8>) {
    if Status::ok(status) || postfix.empty() {
        *ret = Status::absl_new_Status_ref_6cf16(status);
        return;
    }
    {
        let mut t_2 = rt::room!(AlphaNum);
        let mut t_3 = rt::room!(AlphaNum);
        let mut t_4 = rt::room!(AlphaNum);
        rt::temp!(t_1, basic_string<i8>);
        StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
            t_1.p(),
            {
                t_2 = AlphaNum::new_string_view(Status::message(status));
                &raw const t_2
            },
            {
                t_3 = AlphaNum::new(c" >> ".as_ptr());
                &raw const t_3
            },
            {
                t_4 = AlphaNum::new_string_view(postfix);
                &raw const t_4
            },
        );
        SetMessage(ret, status, <basic_string<i8>>::to_string_view(t_1.live()));
    }
}
