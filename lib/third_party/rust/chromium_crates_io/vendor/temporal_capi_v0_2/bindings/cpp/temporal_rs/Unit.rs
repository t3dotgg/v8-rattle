// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Unit.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Unit.hpp

pub type capi_Unit = u32;
pub const Unit_Auto: capi_Unit = 0;
pub const Unit_Nanosecond: capi_Unit = 1;
pub const Unit_Microsecond: capi_Unit = 2;
pub const Unit_Millisecond: capi_Unit = 3;
pub const Unit_Second: capi_Unit = 4;
pub const Unit_Minute: capi_Unit = 5;
pub const Unit_Hour: capi_Unit = 6;
pub const Unit_Day: capi_Unit = 7;
pub const Unit_Week: capi_Unit = 8;
pub const Unit_Month: capi_Unit = 9;
pub const Unit_Year: capi_Unit = 10;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Unit_option {
    pub ok: capi_Unit,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Unit {
    pub value: Unit_Value,
}

pub type Unit_Value = u32;
impl temporal_rs_Unit {
    pub const Auto: Unit_Value = 0;
    pub const Nanosecond: Unit_Value = 1;
    pub const Microsecond: Unit_Value = 2;
    pub const Millisecond: Unit_Value = 3;
    pub const Second: Unit_Value = 4;
    pub const Minute: Unit_Value = 5;
    pub const Hour: Unit_Value = 6;
    pub const Day: Unit_Value = 7;
    pub const Week: Unit_Value = 8;
    pub const Month: Unit_Value = 9;
    pub const Year: Unit_Value = 10;

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn new(v: Unit_Value) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn to_Value(self) -> Unit_Value { self.value }

    #[inline]
    pub unsafe fn AsFFI(self) -> capi_Unit { self.value }
}
