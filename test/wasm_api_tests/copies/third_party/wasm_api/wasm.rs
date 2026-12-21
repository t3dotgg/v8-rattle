// From third_party/wasm-api/wasm.hh

use crate::imports::strncpy;
use crate::lib::memory::unique_ptr;
use crate::lib::string::string;
use crate::third_party::wasm_api::wasm::{Extern, Func, Global, INVALID_SIZE, Name, Val, ValType, destroyer, vec};
use rt::{Place as _, Ptr, Text as _};

impl vec<unique_ptr<Extern, destroyer>> {
    #[inline]
    pub unsafe fn reset(&self) {
        self.m().size = INVALID_SIZE;
        self.data.reset();
    }
}

impl vec<unique_ptr<ValType, destroyer>> {
    #[inline]
    pub unsafe fn make_with_size_val_type(ret: Ptr<Self>, size: usize, init: Ptr<unique_ptr<ValType, destroyer>>) {
        *ret.m() = Self::from_usize(size);
        let _v = rt::guard(ret);
        if ret.to_bool() {
            for i in 0..size {
                let a = init.add(i);
                ret.data.index_2(i).assign_move::<(), (), ()>(a);
            }
        }
        core::mem::forget(_v);
    }

    #[inline]
    pub unsafe fn make_with_args(
        ret: Ptr<Self>,
        args: Ptr<unique_ptr<ValType, destroyer>>,
        args_2: Ptr<unique_ptr<ValType, destroyer>>,
        args_3: Ptr<unique_ptr<ValType, destroyer>>,
        args_4: Ptr<unique_ptr<ValType, destroyer>>,
        args_5: Ptr<unique_ptr<ValType, destroyer>>,
        args_6: Ptr<unique_ptr<ValType, destroyer>>,
        args_7: Ptr<unique_ptr<ValType, destroyer>>,
        args_8: Ptr<unique_ptr<ValType, destroyer>>,
        args_9: Ptr<unique_ptr<ValType, destroyer>>,
        args_10: Ptr<unique_ptr<ValType, destroyer>>,
        args_11: Ptr<unique_ptr<ValType, destroyer>>,
        args_12: Ptr<unique_ptr<ValType, destroyer>>,
        args_13: Ptr<unique_ptr<ValType, destroyer>>,
        args_14: Ptr<unique_ptr<ValType, destroyer>>,
    ) {
        rt::scoped!(
            [unique_ptr<ValType, destroyer>; 14],
            data = [
                unique_ptr::new_move(args),
                unique_ptr::new_move(args_2),
                unique_ptr::new_move(args_3),
                unique_ptr::new_move(args_4),
                unique_ptr::new_move(args_5),
                unique_ptr::new_move(args_6),
                unique_ptr::new_move(args_7),
                unique_ptr::new_move(args_8),
                unique_ptr::new_move(args_9),
                unique_ptr::new_move(args_10),
                unique_ptr::new_move(args_11),
                unique_ptr::new_move(args_12),
                unique_ptr::new_move(args_13),
                unique_ptr::new_move(args_14)
            ]
        );
        Self::make_with_size_val_type(ret, 14, data.p().cast());
    }
}

impl vec<Val> {
    #[inline]
    pub unsafe fn make_with_size_val(ret: Ptr<Self>, size: usize, init: Ptr<Val>) {
        *ret.m() = Self::from_val(size);
        let _v = rt::guard(ret);
        if ret.to_bool() {
            for i in 0..size {
                let a = init.add(i);
                ret.data.index_2(i).assign_move(a);
            }
        }
        core::mem::forget(_v);
    }

    #[inline]
    pub unsafe fn make_with_args(
        ret: Ptr<Self>,
        args: Ptr<Val>,
        args_2: Ptr<Val>,
        args_3: Ptr<Val>,
        args_4: Ptr<Val>,
        args_5: Ptr<Val>,
        args_6: Ptr<Val>,
        args_7: Ptr<Val>,
        args_8: Ptr<Val>,
        args_9: Ptr<Val>,
        args_10: Ptr<Val>,
        args_11: Ptr<Val>,
        args_12: Ptr<Val>,
        args_13: Ptr<Val>,
        args_14: Ptr<Val>,
    ) {
        rt::local!(data, [Val; 14]);
        *data.cast::<Val>().m() = Val::new_move(args);
        *data.cast::<Val>().add(1).m() = Val::new_move(args_2);
        *data.cast::<Val>().add(2).m() = Val::new_move(args_3);
        *data.cast::<Val>().add(3).m() = Val::new_move(args_4);
        *data.cast::<Val>().add(4).m() = Val::new_move(args_5);
        *data.cast::<Val>().add(5).m() = Val::new_move(args_6);
        *data.cast::<Val>().add(6).m() = Val::new_move(args_7);
        *data.cast::<Val>().add(7).m() = Val::new_move(args_8);
        *data.cast::<Val>().add(8).m() = Val::new_move(args_9);
        *data.cast::<Val>().add(9).m() = Val::new_move(args_10);
        *data.cast::<Val>().add(10).m() = Val::new_move(args_11);
        *data.cast::<Val>().add(11).m() = Val::new_move(args_12);
        *data.cast::<Val>().add(12).m() = Val::new_move(args_13);
        *data.cast::<Val>().add(13).m() = Val::new_move(args_14);
        let _data = rt::guard(data);
        Self::make_with_size_val(ret, 14, data.cast());
    }
}

impl Name {
    #[inline]
    pub unsafe fn make_with_string(ret: Ptr<Self>, s: Ptr<string>) {
        *ret.m() = Self::new(s.length());
        let _v = rt::guard(ret);
        if ret.to_bool() {
            strncpy(ret.get_mut().raw(), s.data_mut().raw(), s.length());
        }
        core::mem::forget(_v);
    }
}

impl vec<Ptr<Extern>> {
    #[inline]
    pub unsafe fn make_with_args_func(ret: Ptr<Self>, args: Ptr<Func>) {
        let mut data: [Ptr<Extern>; 1] = [args.cast()];
        Self::make_with_size(ret, 1, data.p().cast());
    }

    #[inline]
    pub unsafe fn make_with_args_global(
        ret: Ptr<Self>,
        args: Ptr<Global>,
        args_2: Ptr<Global>,
        args_3: Ptr<Global>,
        args_4: Ptr<Global>,
    ) {
        let mut data: [Ptr<Extern>; 4] = [args.cast(), args_2.cast(), args_3.cast(), args_4.cast()];
        Self::make_with_size(ret, 4, data.p().cast());
    }
}
