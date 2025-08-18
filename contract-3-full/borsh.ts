import * as borsh from "borsh";

export class switchInstruction {
  is_on: 1 | 0;

  constructor({ is_on }: { is_on: 0 | 1 }) {
    this.is_on = is_on;
  }
}

export const switchSchema: borsh.Schema = { struct: { is_on: "u32" } };

export const SWITCHSIZE = borsh.serialize(
  switchSchema,
  new switchInstruction({ is_on: 0 })
).length;
