// From third_party/wasm-api/wasm.hh

use crate::imports::strncpy;
use crate::lib::memory::{UniquePtrArrayExtern, unique_ptr};
use crate::lib::string::string;
use crate::third_party::wasm_api::wasm::{Extern, Func, Global, INVALID_SIZE, Name, Val, ValType, destroyer, vec};

impl vec<unique_ptr<Extern, destroyer>> {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        (*this).size = INVALID_SIZE;
        UniquePtrArrayExtern::reset_2(&raw mut (*this).data);
    }
}

impl Name {
    #[inline]
    pub unsafe fn make_with_s(ret: *mut Self, s: *mut string) {
        *ret = Self::new(string::length(s));
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            strncpy(Self::get_mut(ret), string::data_mut(s), string::length(s));
        }
        core::mem::forget(_v);
    }
}

impl vec<unique_ptr<ValType, destroyer>> {
    #[inline]
    pub unsafe fn make_with_args_val_type(
        ret: *mut Self,
        args: *mut unique_ptr<ValType, destroyer>,
        args_2: *mut unique_ptr<ValType, destroyer>,
        args_3: *mut unique_ptr<ValType, destroyer>,
        args_4: *mut unique_ptr<ValType, destroyer>,
        args_5: *mut unique_ptr<ValType, destroyer>,
        args_6: *mut unique_ptr<ValType, destroyer>,
        args_7: *mut unique_ptr<ValType, destroyer>,
        args_8: *mut unique_ptr<ValType, destroyer>,
        args_9: *mut unique_ptr<ValType, destroyer>,
        args_10: *mut unique_ptr<ValType, destroyer>,
        args_11: *mut unique_ptr<ValType, destroyer>,
        args_12: *mut unique_ptr<ValType, destroyer>,
        args_13: *mut unique_ptr<ValType, destroyer>,
        args_14: *mut unique_ptr<ValType, destroyer>,
    ) {
        rt::scoped!(
            [unique_ptr<ValType, destroyer>; 14],
            data = [
                unique_ptr::<ValType, destroyer>::new_move(args),
                unique_ptr::<ValType, destroyer>::new_move(args_2),
                unique_ptr::<ValType, destroyer>::new_move(args_3),
                unique_ptr::<ValType, destroyer>::new_move(args_4),
                unique_ptr::<ValType, destroyer>::new_move(args_5),
                unique_ptr::<ValType, destroyer>::new_move(args_6),
                unique_ptr::<ValType, destroyer>::new_move(args_7),
                unique_ptr::<ValType, destroyer>::new_move(args_8),
                unique_ptr::<ValType, destroyer>::new_move(args_9),
                unique_ptr::<ValType, destroyer>::new_move(args_10),
                unique_ptr::<ValType, destroyer>::new_move(args_11),
                unique_ptr::<ValType, destroyer>::new_move(args_12),
                unique_ptr::<ValType, destroyer>::new_move(args_13),
                unique_ptr::<ValType, destroyer>::new_move(args_14)
            ]
        );
        Self::make_with_size_2(ret, 14, &raw mut data as *mut unique_ptr<ValType, destroyer>);
    }
}

impl vec<*mut Extern> {
    #[inline]
    pub unsafe fn make_with_args_func(ret: *mut Self, args: *mut Func) {
        let mut data: [*mut Extern; 1] = [args as *mut Extern];
        Self::make_with_size(ret, 1, &raw mut data as *mut *mut Extern);
    }

    #[inline]
    pub unsafe fn make_with_args_global(
        ret: *mut Self,
        args: *mut Global,
        args_2: *mut Global,
        args_3: *mut Global,
        args_4: *mut Global,
    ) {
        let mut data: [*mut Extern; 4] =
            [args as *mut Extern, args_2 as *mut Extern, args_3 as *mut Extern, args_4 as *mut Extern];
        Self::make_with_size(ret, 4, &raw mut data as *mut *mut Extern);
    }
}

impl vec<Val> {
    #[inline]
    pub unsafe fn make_with_args_val(
        ret: *mut Self,
        args: *mut Val,
        args_2: *mut Val,
        args_3: *mut Val,
        args_4: *mut Val,
        args_5: *mut Val,
        args_6: *mut Val,
        args_7: *mut Val,
        args_8: *mut Val,
        args_9: *mut Val,
        args_10: *mut Val,
        args_11: *mut Val,
        args_12: *mut Val,
        args_13: *mut Val,
        args_14: *mut Val,
    ) {
        rt::local!(data, [Val; 14]);
        *(data as *mut Val) = Val::new_move(args);
        *(data as *mut Val).add(1) = Val::new_move(args_2);
        *(data as *mut Val).add(2) = Val::new_move(args_3);
        *(data as *mut Val).add(3) = Val::new_move(args_4);
        *(data as *mut Val).add(4) = Val::new_move(args_5);
        *(data as *mut Val).add(5) = Val::new_move(args_6);
        *(data as *mut Val).add(6) = Val::new_move(args_7);
        *(data as *mut Val).add(7) = Val::new_move(args_8);
        *(data as *mut Val).add(8) = Val::new_move(args_9);
        *(data as *mut Val).add(9) = Val::new_move(args_10);
        *(data as *mut Val).add(10) = Val::new_move(args_11);
        *(data as *mut Val).add(11) = Val::new_move(args_12);
        *(data as *mut Val).add(12) = Val::new_move(args_13);
        *(data as *mut Val).add(13) = Val::new_move(args_14);
        let _data = rt::guard(data);
        Self::make_with_size_2(ret, 14, data as *mut Val);
    }
}
