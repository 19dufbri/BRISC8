module register_file(
    input logic [7:0] main_bus,
    input logic reset,
    input logic clock,

    input logic [1:0] ctl_a_select,
    input logic [1:0] ctl_b_select,
    input logic ctl_write_en,
    input logic ctl_swap_en,
    input logic ctl_address_select,
    input logic ctl_inc_pc,
    input logic ctl_skl,

    input logic alu_a_lt_b,

    output logic [7:0] reg_a,
    output logic [7:0] reg_b,
    output logic [7:0] reg_address

    // output logic [31:0] dbg_reg_state
);
    logic [3:0] write_select_decode;
    logic [3:0][7:0] data_in_decode;
    always_comb begin : register_select_decode
        for (int i = 0; i < 4; i++) begin : register_select_decode_loop
            if (ctl_inc_pc || (ctl_skl && alu_a_lt_b)) begin
                data_in_decode[i] = i[1:0] == 2'b11 ? data_out_decode[3]+1 :  main_bus;
                write_select_decode[i] = i[1:0] == 2'b11 ? 1 : 0;
            end else if (ctl_swap_en) begin : register_select_decode_swap
                data_in_decode[i] = (i[1:0] == ctl_a_select) ? data_out_decode[ctl_b_select] :
                                    (i[1:0] == ctl_b_select) ? data_out_decode[ctl_a_select] :
                                    main_bus;
                write_select_decode[i] = i[1:0] == ctl_a_select || i[1:0] == ctl_b_select;
            end else begin : register_select_decode_not_swap
                data_in_decode[i] = main_bus;
                write_select_decode[i] = i[1:0] == ctl_a_select ? ctl_write_en : 0;
            end
        end
    end

    logic [3:0][7:0] data_out_decode;
    register8 registers[3:0] (
        .data_in (data_in_decode),
        .reset (reset),
        .clock (clock),
        .select (write_select_decode),
        .data_out (data_out_decode)
    );

    assign reg_a = data_out_decode[ctl_a_select];
    assign reg_b = data_out_decode[ctl_b_select];
    assign reg_address = data_out_decode[ctl_address_select ? ctl_b_select : 3];

    //assign dbg_reg_state = {data_out_decode[3], data_out_decode[2], data_out_decode[1], data_out_decode[0]};
endmodule
