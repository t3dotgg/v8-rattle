// From src/gen/intl-wasm/interface-descriptors.inc

use crate::src::codegen::interface_descriptors::{StaticCallInterfaceDescriptor, kMaxTFSBuiltinRegisterParams};

#[cfg(feature = "cctest")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlattenIntoArrayWithMapFnDescriptor {
    pub base: StaticCallInterfaceDescriptor<FlattenIntoArrayWithMapFnDescriptor>,
}

#[cfg(feature = "cctest")]
pub type FlattenIntoArrayWithMapFnDescriptor_ParameterIndices = i32;
#[cfg(feature = "cctest")]
impl FlattenIntoArrayWithMapFnDescriptor {
    pub const __dummy: FlattenIntoArrayWithMapFnDescriptor_ParameterIndices = -1;
    pub const kTarget: FlattenIntoArrayWithMapFnDescriptor_ParameterIndices = 0;
    pub const kSource: FlattenIntoArrayWithMapFnDescriptor_ParameterIndices = 1;
    pub const kSourceLength: FlattenIntoArrayWithMapFnDescriptor_ParameterIndices = 2;
    pub const kStart: FlattenIntoArrayWithMapFnDescriptor_ParameterIndices = 3;
    pub const kDepth: FlattenIntoArrayWithMapFnDescriptor_ParameterIndices = 4;
    pub const kMapfn: FlattenIntoArrayWithMapFnDescriptor_ParameterIndices = 5;
    pub const kThisArgs: FlattenIntoArrayWithMapFnDescriptor_ParameterIndices = 6;
    pub const kParameterCount: FlattenIntoArrayWithMapFnDescriptor_ParameterIndices = 7;
    pub const kContext: FlattenIntoArrayWithMapFnDescriptor_ParameterIndices =
        FlattenIntoArrayWithMapFnDescriptor::kParameterCount;

    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }

    pub const kMaxRegisterParams: i32 = kMaxTFSBuiltinRegisterParams;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntAddNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntAddNoThrowDescriptor>,
}

pub type BigIntAddNoThrowDescriptor_ParameterIndices = i32;
impl BigIntAddNoThrowDescriptor {
    pub const __dummy: BigIntAddNoThrowDescriptor_ParameterIndices = -1;
    pub const kX: BigIntAddNoThrowDescriptor_ParameterIndices = 0;
    pub const kY: BigIntAddNoThrowDescriptor_ParameterIndices = 1;
    pub const kParameterCount: BigIntAddNoThrowDescriptor_ParameterIndices = 2;
    pub const kContext: BigIntAddNoThrowDescriptor_ParameterIndices = BigIntAddNoThrowDescriptor::kParameterCount;

    pub const kMaxRegisterParams: i32 = kMaxTFSBuiltinRegisterParams;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntSubtractNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntSubtractNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntMultiplyNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntMultiplyNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntDivideNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntDivideNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntModulusNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntModulusNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBitwiseAndNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntBitwiseAndNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBitwiseOrNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntBitwiseOrNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBitwiseXorNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntBitwiseXorNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntShiftLeftNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntShiftLeftNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntShiftRightNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntShiftRightNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntEqualDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntEqualDescriptor>,
}

pub type BigIntEqualDescriptor_ParameterIndices = i32;
impl BigIntEqualDescriptor {
    pub const __dummy: BigIntEqualDescriptor_ParameterIndices = -1;
    pub const kX: BigIntEqualDescriptor_ParameterIndices = 0;
    pub const kY: BigIntEqualDescriptor_ParameterIndices = 1;
    pub const kParameterCount: BigIntEqualDescriptor_ParameterIndices = 2;
    pub const kContext: BigIntEqualDescriptor_ParameterIndices = BigIntEqualDescriptor::kParameterCount;

    pub const kMaxRegisterParams: i32 = kMaxTFSBuiltinRegisterParams;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntLessThanDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntLessThanDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntLessThanOrEqualDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntLessThanOrEqualDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntUnaryMinusDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntUnaryMinusDescriptor>,
}

pub type BigIntUnaryMinusDescriptor_ParameterIndices = i32;
impl BigIntUnaryMinusDescriptor {
    pub const __dummy: BigIntUnaryMinusDescriptor_ParameterIndices = -1;
    pub const kBigint: BigIntUnaryMinusDescriptor_ParameterIndices = 0;
    pub const kParameterCount: BigIntUnaryMinusDescriptor_ParameterIndices = 1;
    pub const kContext: BigIntUnaryMinusDescriptor_ParameterIndices = BigIntUnaryMinusDescriptor::kParameterCount;

    pub const kMaxRegisterParams: i32 = kMaxTFSBuiltinRegisterParams;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToStringDescriptor>,
}

pub type ToStringDescriptor_ParameterIndices = i32;
impl ToStringDescriptor {
    pub const __dummy: ToStringDescriptor_ParameterIndices = -1;
    pub const kO: ToStringDescriptor_ParameterIndices = 0;
    pub const kParameterCount: ToStringDescriptor_ParameterIndices = 1;
    pub const kContext: ToStringDescriptor_ParameterIndices = ToStringDescriptor::kParameterCount;

    pub const kMaxRegisterParams: i32 = kMaxTFSBuiltinRegisterParams;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringConvertSymbolDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToStringConvertSymbolDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewClosureBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewClosureBaselineDescriptor>,
}

pub type FastNewClosureBaselineDescriptor_ParameterIndices = i32;
impl FastNewClosureBaselineDescriptor {
    pub const __dummy: FastNewClosureBaselineDescriptor_ParameterIndices = -1;
    pub const kSharedFunctionInfo: FastNewClosureBaselineDescriptor_ParameterIndices = 0;
    pub const kFeedbackCell: FastNewClosureBaselineDescriptor_ParameterIndices = 1;
    pub const kParameterCount: FastNewClosureBaselineDescriptor_ParameterIndices = 2;
    pub const kContext: FastNewClosureBaselineDescriptor_ParameterIndices =
        FastNewClosureBaselineDescriptor::kParameterCount;

    pub const kNoContext: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewFunctionContextEvalDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewFunctionContextEvalDescriptor>,
}

pub type FastNewFunctionContextEvalDescriptor_ParameterIndices = i32;
impl FastNewFunctionContextEvalDescriptor {
    pub const __dummy: FastNewFunctionContextEvalDescriptor_ParameterIndices = -1;
    pub const kScopeInfo: FastNewFunctionContextEvalDescriptor_ParameterIndices = 0;
    pub const kSlots: FastNewFunctionContextEvalDescriptor_ParameterIndices = 1;
    pub const kParameterCount: FastNewFunctionContextEvalDescriptor_ParameterIndices = 2;
    pub const kContext: FastNewFunctionContextEvalDescriptor_ParameterIndices =
        FastNewFunctionContextEvalDescriptor::kParameterCount;

    pub const kMaxRegisterParams: i32 = kMaxTFSBuiltinRegisterParams;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewFunctionContextFunctionDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewFunctionContextFunctionDescriptor>,
}

pub type FastNewFunctionContextFunctionDescriptor_ParameterIndices = i32;
impl FastNewFunctionContextFunctionDescriptor {
    pub const __dummy: FastNewFunctionContextFunctionDescriptor_ParameterIndices = -1;
    pub const kScopeInfo: FastNewFunctionContextFunctionDescriptor_ParameterIndices = 0;
    pub const kSlots: FastNewFunctionContextFunctionDescriptor_ParameterIndices = 1;
    pub const kParameterCount: FastNewFunctionContextFunctionDescriptor_ParameterIndices = 2;
    pub const kContext: FastNewFunctionContextFunctionDescriptor_ParameterIndices =
        FastNewFunctionContextFunctionDescriptor::kParameterCount;

    pub const kMaxRegisterParams: i32 = kMaxTFSBuiltinRegisterParams;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewFunctionContextFunctionWithCellsDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewFunctionContextFunctionWithCellsDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateRegExpLiteralDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateRegExpLiteralDescriptor>,
}

pub type CreateRegExpLiteralDescriptor_ParameterIndices = i32;
impl CreateRegExpLiteralDescriptor {
    pub const __dummy: CreateRegExpLiteralDescriptor_ParameterIndices = -1;
    pub const kMaybeFeedbackVector: CreateRegExpLiteralDescriptor_ParameterIndices = 0;
    pub const kSlot: CreateRegExpLiteralDescriptor_ParameterIndices = 1;
    pub const kPattern: CreateRegExpLiteralDescriptor_ParameterIndices = 2;
    pub const kFlags: CreateRegExpLiteralDescriptor_ParameterIndices = 3;
    pub const kParameterCount: CreateRegExpLiteralDescriptor_ParameterIndices = 4;
    pub const kContext: CreateRegExpLiteralDescriptor_ParameterIndices = CreateRegExpLiteralDescriptor::kParameterCount;

    pub const kMaxRegisterParams: i32 = kMaxTFSBuiltinRegisterParams;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateShallowArrayLiteralDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateShallowArrayLiteralDescriptor>,
}

pub type CreateShallowArrayLiteralDescriptor_ParameterIndices = i32;
impl CreateShallowArrayLiteralDescriptor {
    pub const __dummy: CreateShallowArrayLiteralDescriptor_ParameterIndices = -1;
    pub const kMaybeFeedbackVector: CreateShallowArrayLiteralDescriptor_ParameterIndices = 0;
    pub const kSlot: CreateShallowArrayLiteralDescriptor_ParameterIndices = 1;
    pub const kConstantElements: CreateShallowArrayLiteralDescriptor_ParameterIndices = 2;
    pub const kFlags: CreateShallowArrayLiteralDescriptor_ParameterIndices = 3;
    pub const kParameterCount: CreateShallowArrayLiteralDescriptor_ParameterIndices = 4;
    pub const kContext: CreateShallowArrayLiteralDescriptor_ParameterIndices =
        CreateShallowArrayLiteralDescriptor::kParameterCount;

    pub const kMaxRegisterParams: i32 = kMaxTFSBuiltinRegisterParams;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateEmptyArrayLiteralDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateEmptyArrayLiteralDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateShallowObjectLiteralDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateShallowObjectLiteralDescriptor>,
}

pub type CreateShallowObjectLiteralDescriptor_ParameterIndices = i32;
impl CreateShallowObjectLiteralDescriptor {
    pub const __dummy: CreateShallowObjectLiteralDescriptor_ParameterIndices = -1;
    pub const kMaybeFeedbackVector: CreateShallowObjectLiteralDescriptor_ParameterIndices = 0;
    pub const kSlot: CreateShallowObjectLiteralDescriptor_ParameterIndices = 1;
    pub const kDesc: CreateShallowObjectLiteralDescriptor_ParameterIndices = 2;
    pub const kFlags: CreateShallowObjectLiteralDescriptor_ParameterIndices = 3;
    pub const kParameterCount: CreateShallowObjectLiteralDescriptor_ParameterIndices = 4;
    pub const kContext: CreateShallowObjectLiteralDescriptor_ParameterIndices =
        CreateShallowObjectLiteralDescriptor::kParameterCount;

    pub const kMaxRegisterParams: i32 = kMaxTFSBuiltinRegisterParams;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateEmptyLiteralObjectDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateEmptyLiteralObjectDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumericDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToNumericDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberToStringDescriptor {
    pub base: StaticCallInterfaceDescriptor<NumberToStringDescriptor>,
}

pub type NumberToStringDescriptor_ParameterIndices = i32;
impl NumberToStringDescriptor {
    pub const __dummy: NumberToStringDescriptor_ParameterIndices = -1;
    pub const kInput: NumberToStringDescriptor_ParameterIndices = 0;
    pub const kParameterCount: NumberToStringDescriptor_ParameterIndices = 1;
    pub const kContext: NumberToStringDescriptor_ParameterIndices = NumberToStringDescriptor::kParameterCount;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiToStringDescriptor {
    pub base: StaticCallInterfaceDescriptor<SmiToStringDescriptor>,
}

pub type SmiToStringDescriptor_ParameterIndices = i32;
impl SmiToStringDescriptor {
    pub const __dummy: SmiToStringDescriptor_ParameterIndices = -1;
    pub const kInput: SmiToStringDescriptor_ParameterIndices = 0;
    pub const kParameterCount: SmiToStringDescriptor_ParameterIndices = 1;
    pub const kContext: SmiToStringDescriptor_ParameterIndices = SmiToStringDescriptor::kParameterCount;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32ToStringDescriptor {
    pub base: StaticCallInterfaceDescriptor<Int32ToStringDescriptor>,
}

pub type Int32ToStringDescriptor_ParameterIndices = i32;
impl Int32ToStringDescriptor {
    pub const __dummy: Int32ToStringDescriptor_ParameterIndices = -1;
    pub const kInput: Int32ToStringDescriptor_ParameterIndices = 0;
    pub const kParameterCount: Int32ToStringDescriptor_ParameterIndices = 1;
    pub const kContext: Int32ToStringDescriptor_ParameterIndices = Int32ToStringDescriptor::kParameterCount;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBooleanDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToBooleanDescriptor>,
}

impl ToBooleanDescriptor {
    pub const kNoContext: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBooleanForBaselineJumpDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToBooleanForBaselineJumpDescriptor>,
}

impl ToBooleanForBaselineJumpDescriptor {
    pub const kNoContext: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNameDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToNameDescriptor>,
}

pub type ToNameDescriptor_ParameterIndices = i32;
impl ToNameDescriptor {
    pub const __dummy: ToNameDescriptor_ParameterIndices = -1;
    pub const kInput: ToNameDescriptor_ParameterIndices = 0;
    pub const kParameterCount: ToNameDescriptor_ParameterIndices = 1;
    pub const kContext: ToNameDescriptor_ParameterIndices = ToNameDescriptor::kParameterCount;

    pub const kMaxRegisterParams: i32 = kMaxTFSBuiltinRegisterParams;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToObjectDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToObjectDescriptor>,
}

pub type ToObjectDescriptor_ParameterIndices = i32;
impl ToObjectDescriptor {
    pub const __dummy: ToObjectDescriptor_ParameterIndices = -1;
    pub const kInput: ToObjectDescriptor_ParameterIndices = 0;
    pub const kParameterCount: ToObjectDescriptor_ParameterIndices = 1;
    pub const kContext: ToObjectDescriptor_ParameterIndices = ToObjectDescriptor::kParameterCount;

    pub const kMaxRegisterParams: i32 = kMaxTFSBuiltinRegisterParams;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncBlockCounterDescriptor {
    pub base: StaticCallInterfaceDescriptor<IncBlockCounterDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTemplateObjectDescriptor {
    pub base: StaticCallInterfaceDescriptor<GetTemplateObjectDescriptor>,
}

pub type GetTemplateObjectDescriptor_ParameterIndices = i32;
impl GetTemplateObjectDescriptor {
    pub const __dummy: GetTemplateObjectDescriptor_ParameterIndices = -1;
    pub const kShared: GetTemplateObjectDescriptor_ParameterIndices = 0;
    pub const kDescription: GetTemplateObjectDescriptor_ParameterIndices = 1;
    pub const kSlot: GetTemplateObjectDescriptor_ParameterIndices = 2;
    pub const kMaybeFeedbackVector: GetTemplateObjectDescriptor_ParameterIndices = 3;
    pub const kParameterCount: GetTemplateObjectDescriptor_ParameterIndices = 4;
    pub const kContext: GetTemplateObjectDescriptor_ParameterIndices = GetTemplateObjectDescriptor::kParameterCount;

    pub const kMaxRegisterParams: i32 = kMaxTFSBuiltinRegisterParams;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInNextDescriptor {
    pub base: StaticCallInterfaceDescriptor<ForInNextDescriptor>,
}

pub type ForInNextDescriptor_ParameterIndices = i32;
impl ForInNextDescriptor {
    pub const __dummy: ForInNextDescriptor_ParameterIndices = -1;
    pub const kSlot: ForInNextDescriptor_ParameterIndices = 0;
    pub const kReceiver: ForInNextDescriptor_ParameterIndices = 1;
    pub const kCacheArray: ForInNextDescriptor_ParameterIndices = 2;
    pub const kCacheType: ForInNextDescriptor_ParameterIndices = 3;
    pub const kCacheIndex: ForInNextDescriptor_ParameterIndices = 4;
    pub const kFeedbackVector: ForInNextDescriptor_ParameterIndices = 5;
    pub const kParameterCount: ForInNextDescriptor_ParameterIndices = 6;
    pub const kContext: ForInNextDescriptor_ParameterIndices = ForInNextDescriptor::kParameterCount;

    pub const kMaxRegisterParams: i32 = kMaxTFSBuiltinRegisterParams;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetImportMetaObjectBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<GetImportMetaObjectBaselineDescriptor>,
}

impl GetImportMetaObjectBaselineDescriptor {
    pub const kNoContext: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetIteratorWithFeedbackDescriptor {
    pub base: StaticCallInterfaceDescriptor<GetIteratorWithFeedbackDescriptor>,
}

pub type GetIteratorWithFeedbackDescriptor_ParameterIndices = i32;
impl GetIteratorWithFeedbackDescriptor {
    pub const __dummy: GetIteratorWithFeedbackDescriptor_ParameterIndices = -1;
    pub const kReceiver: GetIteratorWithFeedbackDescriptor_ParameterIndices = 0;
    pub const kLoadSlot: GetIteratorWithFeedbackDescriptor_ParameterIndices = 1;
    pub const kCallSlot: GetIteratorWithFeedbackDescriptor_ParameterIndices = 2;
    pub const kMaybeFeedbackVector: GetIteratorWithFeedbackDescriptor_ParameterIndices = 3;
    pub const kParameterCount: GetIteratorWithFeedbackDescriptor_ParameterIndices = 4;
    pub const kContext: GetIteratorWithFeedbackDescriptor_ParameterIndices =
        GetIteratorWithFeedbackDescriptor::kParameterCount;

    pub const kMaxRegisterParams: i32 = kMaxTFSBuiltinRegisterParams;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetIteratorBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<GetIteratorBaselineDescriptor>,
}

impl GetIteratorBaselineDescriptor {
    pub const kNoContext: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateAsyncFromSyncIteratorBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateAsyncFromSyncIteratorBaselineDescriptor>,
}

impl CreateAsyncFromSyncIteratorBaselineDescriptor {
    pub const kNoContext: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<ForOfNextBaselineDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayDestructureDescriptor {
    pub base: StaticCallInterfaceDescriptor<ArrayDestructureDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FulfillPromiseDescriptor {
    pub base: StaticCallInterfaceDescriptor<FulfillPromiseDescriptor>,
}

pub type FulfillPromiseDescriptor_ParameterIndices = i32;
impl FulfillPromiseDescriptor {
    pub const __dummy: FulfillPromiseDescriptor_ParameterIndices = -1;
    pub const kPromise: FulfillPromiseDescriptor_ParameterIndices = 0;
    pub const kValue: FulfillPromiseDescriptor_ParameterIndices = 1;
    pub const kParameterCount: FulfillPromiseDescriptor_ParameterIndices = 2;
    pub const kContext: FulfillPromiseDescriptor_ParameterIndices = FulfillPromiseDescriptor::kParameterCount;

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RejectPromiseDescriptor {
    pub base: StaticCallInterfaceDescriptor<RejectPromiseDescriptor>,
}

#[cfg(feature = "builtins")]
impl RejectPromiseDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewSloppyArgumentsElementsDescriptor {
    pub base: StaticCallInterfaceDescriptor<NewSloppyArgumentsElementsDescriptor>,
}

pub type NewSloppyArgumentsElementsDescriptor_ParameterIndices = i32;
impl NewSloppyArgumentsElementsDescriptor {
    pub const __dummy: NewSloppyArgumentsElementsDescriptor_ParameterIndices = -1;
    pub const kFrame: NewSloppyArgumentsElementsDescriptor_ParameterIndices = 0;
    pub const kFormalParameterCount: NewSloppyArgumentsElementsDescriptor_ParameterIndices = 1;
    pub const kArgumentCount: NewSloppyArgumentsElementsDescriptor_ParameterIndices = 2;
    pub const kParameterCount: NewSloppyArgumentsElementsDescriptor_ParameterIndices = 3;
    pub const kContext: NewSloppyArgumentsElementsDescriptor_ParameterIndices =
        NewSloppyArgumentsElementsDescriptor::kParameterCount;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewStrictArgumentsElementsDescriptor {
    pub base: StaticCallInterfaceDescriptor<NewStrictArgumentsElementsDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewRestArgumentsElementsDescriptor {
    pub base: StaticCallInterfaceDescriptor<NewRestArgumentsElementsDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewSloppyArgumentsDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewSloppyArgumentsDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewStrictArgumentsDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewStrictArgumentsDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewRestArgumentsDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewRestArgumentsDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadFromContextCellDescriptor {
    pub base: StaticCallInterfaceDescriptor<LoadFromContextCellDescriptor>,
}

impl LoadFromContextCellDescriptor {
    pub const kNoContext: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreCurrentContextElementBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<StoreCurrentContextElementBaselineDescriptor>,
}

impl StoreCurrentContextElementBaselineDescriptor {
    pub const kNoContext: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreContextElementBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<StoreContextElementBaselineDescriptor>,
}

impl StoreContextElementBaselineDescriptor {
    pub const kNoContext: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachContextCellDescriptor {
    pub base: StaticCallInterfaceDescriptor<DetachContextCellDescriptor>,
}

pub type DetachContextCellDescriptor_ParameterIndices = i32;
impl DetachContextCellDescriptor {
    pub const __dummy: DetachContextCellDescriptor_ParameterIndices = -1;
    pub const kTheContext: DetachContextCellDescriptor_ParameterIndices = 0;
    pub const kNewValue: DetachContextCellDescriptor_ParameterIndices = 1;
    pub const kI: DetachContextCellDescriptor_ParameterIndices = 2;
    pub const kParameterCount: DetachContextCellDescriptor_ParameterIndices = 3;
    pub const kContext: DetachContextCellDescriptor_ParameterIndices = DetachContextCellDescriptor::kParameterCount;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIndexOfDescriptor {
    pub base: StaticCallInterfaceDescriptor<StringIndexOfDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFastLocaleCompareDescriptor {
    pub base: StaticCallInterfaceDescriptor<StringFastLocaleCompareDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInt32ToHeapNumberDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmInt32ToHeapNumberDescriptor>,
}

impl WasmInt32ToHeapNumberDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTaggedNonSmiToInt32Descriptor {
    pub base: StaticCallInterfaceDescriptor<WasmTaggedNonSmiToInt32Descriptor>,
}

impl WasmTaggedNonSmiToInt32Descriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTaggedToFloat64Descriptor {
    pub base: StaticCallInterfaceDescriptor<WasmTaggedToFloat64Descriptor>,
}

impl WasmTaggedToFloat64Descriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryGrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmMemoryGrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInternalFunctionCreateExternalDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmInternalFunctionCreateExternalDescriptor>,
}

impl WasmInternalFunctionCreateExternalDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmThrowRefDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmThrowRefDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRethrowExplicitContextDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmRethrowExplicitContextDescriptor>,
}

pub type WasmRethrowExplicitContextDescriptor_ParameterIndices = i32;
impl WasmRethrowExplicitContextDescriptor {
    pub const __dummy: WasmRethrowExplicitContextDescriptor_ParameterIndices = -1;
    pub const kException: WasmRethrowExplicitContextDescriptor_ParameterIndices = 0;
    pub const kExplicitContext: WasmRethrowExplicitContextDescriptor_ParameterIndices = 1;
    pub const kParameterCount: WasmRethrowExplicitContextDescriptor_ParameterIndices = 2;
    pub const kContext: WasmRethrowExplicitContextDescriptor_ParameterIndices =
        WasmRethrowExplicitContextDescriptor::kParameterCount;

    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }

    pub const kMaxRegisterParams: i32 = kMaxTFSBuiltinRegisterParams;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGrowableStackGuardDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmGrowableStackGuardDescriptor>,
}

impl WasmGrowableStackGuardDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackGuardDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmStackGuardDescriptor>,
}

impl WasmStackGuardDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTraceGlobalDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmTraceGlobalDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTraceMemoryDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmTraceMemoryDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTraceExitDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmTraceExitDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmAllocateJSArrayDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmAllocateJSArrayDescriptor>,
}

impl WasmAllocateJSArrayDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}
