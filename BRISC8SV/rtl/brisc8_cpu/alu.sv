module alu(
    input logic [7:0] reg_a_input,
    input logic [7:0] reg_b_input,
    input logic [3:0] ctl_immediate,
    input logic ctl_load_immediate,
    input logic ctl_immediate_hilo,
    input logic ctl_operation_type,

    output logic [7:0] alu_data_out,
    output logic alu_a_lt_b
);
    always_comb begin
        if (ctl_load_immediate) begin
            if (!ctl_immediate_hilo) begin
                // low
                alu_data_out = { ctl_immediate[3], ctl_immediate[3], ctl_immediate[3], ctl_immediate[3], ctl_immediate[3:0] };
            end else begin
                // high
                alu_data_out = { ctl_immediate[3:0], reg_a_input[3:0] };
            end
        end else begin
            if (!ctl_operation_type) begin
                // add
                alu_data_out = reg_a_input + reg_b_input;
            end else begin
                // nand
                alu_data_out = ~(reg_a_input & reg_b_input);
            end
        end

        alu_a_lt_b = reg_a_input < reg_b_input;
    end
endmodule
