// From third_party/fuzztest/src/fuzztest/internal/status.cc

use crate::experimental::redline::fast::scope::Call;
use crate::imports::str_cat_with_c;
use crate::lib::absl::functional::function_ref::FunctionRef_17;
use crate::lib::absl::strings::cord::Cord;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::third_party::abseil_cpp::absl::status::status::Status;

pub unsafe fn set_message(ret: *mut Status, status: *const Status, message: basic_string_view<i8, CharTraitsI8>) {
    *ret = Status::with_code_and_msg(
        Status::code(status),
        message,
        SourceLocation::current(
            rt::zeroed!(PrivateTag),
            9,
            c"../../third_party/fuzztest/src/fuzztest/internal/status.cc".as_ptr(),
        ),
    );
    let _result = rt::guard(ret);
    Status::for_each_payload(
        status,
        FunctionRef_17::new::<*mut SetMessageClosure, SetMessageClosure>(&mut SetMessageClosure { result: ret }),
    );
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetMessageClosure {
    pub result: *mut Status,
}

impl SetMessageClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, type_url: basic_string_view<i8, CharTraitsI8>, payload: *const Cord) {
        {
            rt::temp!(t, Cord);
            Status::set_payload((*this).result, type_url, {
                Cord::construct_copy(t.p(), payload);
                t.live()
            });
        }
    }
}

impl Call<basic_string_view<i8, CharTraitsI8>, *const Cord> for SetMessageClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, type_url: basic_string_view<i8, CharTraitsI8>, payload: *const Cord) {
        SetMessageClosure::call(this, type_url, payload)
    }
}

/// Prefix status error message with `prefix`, if `status` is not OK.
pub unsafe fn prefix(ret: *mut Status, status: *const Status, prefix: basic_string_view<i8, CharTraitsI8>) {
    if Status::ok(status) || prefix.empty() {
        *ret = Status::new_copy(status);
        return;
    }
    {
        let mut t = rt::room!(AlphaNum);
        let mut t_2 = rt::room!(AlphaNum);
        let mut t_3 = rt::room!(AlphaNum);
        rt::temp!(t_4, basic_string<i8>);
        str_cat_with_c(
            t_4.p(),
            {
                t = AlphaNum::from_string_view(prefix);
                &raw const t
            },
            {
                t_2 = AlphaNum::new(c" >> ".as_ptr());
                &raw const t_2
            },
            {
                t_3 = AlphaNum::from_string_view(Status::message(status));
                &raw const t_3
            },
        );
        set_message(ret, status, <basic_string<i8>>::to_string_view(t_4.live()));
    }
}

/// Postfix status error message with `postfix`, if `status` is not OK.
pub unsafe fn postfix(ret: *mut Status, status: *const Status, postfix: basic_string_view<i8, CharTraitsI8>) {
    if Status::ok(status) || postfix.empty() {
        *ret = Status::new_copy(status);
        return;
    }
    {
        let mut t = rt::room!(AlphaNum);
        let mut t_2 = rt::room!(AlphaNum);
        let mut t_3 = rt::room!(AlphaNum);
        rt::temp!(t_4, basic_string<i8>);
        str_cat_with_c(
            t_4.p(),
            {
                t = AlphaNum::from_string_view(Status::message(status));
                &raw const t
            },
            {
                t_2 = AlphaNum::new(c" >> ".as_ptr());
                &raw const t_2
            },
            {
                t_3 = AlphaNum::from_string_view(postfix);
                &raw const t_3
            },
        );
        set_message(ret, status, <basic_string<i8>>::to_string_view(t_4.live()));
    }
}
