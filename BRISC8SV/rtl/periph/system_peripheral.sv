module system_peripheral (
    input logic clock,
    input logic reset,

    input logic [7:0] bus_wdata,
    input logic [7:0] bus_addr,
    input logic bus_ctl_rw,
    input logic periph_select,
    output logic [7:0] bus_rdata,

    output logic halt
);
    assign bus_rdata = 'h00;

    always_ff @(negedge clock) begin
        if (reset) begin
            halt <= 0;
        end else if (!bus_ctl_rw && periph_select) begin
            halt <= 1;
        end
    end
endmodule
