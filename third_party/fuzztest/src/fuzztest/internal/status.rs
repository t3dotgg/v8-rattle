// From third_party/fuzztest/src/fuzztest/internal/status.cc

use crate::imports::str_cat_with_alpha_num;
use crate::lib::absl::strings::cord::Cord;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn set_message(ret: Ptr<Status>, status: Ptr<Status>, message: string_view) {
    *ret.m() = Status::with_code_and_msg(
        status.code(),
        message,
        SourceLocation::current(
            rt::zeroed!(PrivateTag),
            9,
            c"../../third_party/fuzztest/src/fuzztest/internal/status.cc".p(),
        ),
    );
    let _result = rt::guard(ret);
    status.for_each_payload(rt::function_ref!(move |type_url: string_view, payload: Ptr<Cord>| {
        rt::object!(t = Cord::construct_copy(payload));
        ret.set_payload(type_url, t);
    }));
    core::mem::forget(_result);
}

/// Prefix status error message with `prefix`, if `status` is not OK.
pub unsafe fn prefix(ret: Ptr<Status>, status: Ptr<Status>, prefix: string_view) {
    if status.ok() || prefix.empty() {
        *ret.m() = Status::new_copy(status);
        return;
    }
    let mut t = AlphaNum::from_string_view(prefix);
    let mut t_2 = AlphaNum::new(c" >> ".p());
    let mut t_3 = AlphaNum::from_string_view(status.message());
    rt::temp!(t_4, string);
    str_cat_with_alpha_num(t_4.p().raw(), t.p().raw(), t_2.p().raw(), t_3.p().raw());
    set_message(ret, status, t_4.live().to_basic_string_view());
}

/// Postfix status error message with `postfix`, if `status` is not OK.
pub unsafe fn postfix(ret: Ptr<Status>, status: Ptr<Status>, postfix: string_view) {
    if status.ok() || postfix.empty() {
        *ret.m() = Status::new_copy(status);
        return;
    }
    let mut t = AlphaNum::from_string_view(status.message());
    let mut t_2 = AlphaNum::new(c" >> ".p());
    let mut t_3 = AlphaNum::from_string_view(postfix);
    rt::temp!(t_4, string);
    str_cat_with_alpha_num(t_4.p().raw(), t.p().raw(), t_2.p().raw(), t_3.p().raw());
    set_message(ret, status, t_4.live().to_basic_string_view());
}
