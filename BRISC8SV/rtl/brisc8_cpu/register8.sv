module register8(
    input logic [7:0] data_in,
    input logic reset,
    input logic clock,
    input logic select,
    output logic [7:0] data_out
);
    always @(posedge clock) begin
        if (reset) begin
            data_out <= 0;
        end else if (select) begin
            data_out <= data_in;
        end
    end
endmodule;
