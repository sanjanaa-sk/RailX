use std::io::{self, Write};
use std::fs::OpenOptions;
use std::fs::File;

#[derive(Clone)]
struct Ticket {
    id: u32,
    name: String,
    age: u32,
    train_number: u32,
    train_name: String,
    source: String,
    destination: String,
    fare: f64,
    payment_status: String,
}

struct WaitingPassenger {
    name: String,
    age: u32,
    train_number: u32,
    train_name: String,
}

struct Train {
    number: u32,
    name: String,
    source: String,
    destination: String,
    seats: u32,
    departure_time: String,
    arrival_time: String,
    fare: f64,
}

struct Refund {
    ticket_id: u32,
    passenger_name: String,
    train_name: String,
    original_fare: f64,
    cancellation_charge: f64,
    refund_amount: f64,
    refund_status: String,
}

fn save_ticket(ticket: &Ticket) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("tickets.txt")
        .expect("Unable to open file");

    writeln!(
        file,
        "{},{},{},{},{},{},{},{},{}",
        ticket.id,
        ticket.name,
        ticket.age,
        ticket.train_number,
        ticket.train_name,
        ticket.source,
        ticket.destination,
        ticket.fare,
        ticket.payment_status
    )
    .expect("Unable to save ticket");
}

fn save_refund(refund: &Refund) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("refunds.txt")
        .expect("Unable to open refund file");

    writeln!(
        file,
        "{},{},{},{},{},{},{}",
        refund.ticket_id,
        refund.passenger_name,
        refund.train_name,
        refund.original_fare,
        refund.cancellation_charge,
        refund.refund_amount,
        refund.refund_status
    )
    .expect("Unable to save refund");
}

fn load_refunds() -> Vec<Refund> {
    let mut refunds = Vec::new();

    if let Ok(content) = std::fs::read_to_string("refunds.txt") {
        for line in content.lines() {
            let parts: Vec<&str> = line.split(',').collect();

            if parts.len() == 7 {
                refunds.push(Refund {
                    ticket_id: parts[0].parse().unwrap_or(0),
                    passenger_name: parts[1].to_string(),
                    train_name: parts[2].to_string(),
                    original_fare: parts[3].parse().unwrap_or(0.0),
                    cancellation_charge: parts[4].parse().unwrap_or(0.0),
                    refund_amount: parts[5].parse().unwrap_or(0.0),
                    refund_status: parts[6].to_string(),
                });
            }
        }
    }

    refunds
}

fn load_tickets() -> Vec<Ticket> {
    let mut tickets = Vec::new();

    if let Ok(content) = std::fs::read_to_string("tickets.txt") {
        for line in content.lines() {
            let parts: Vec<&str> = line.split(',').collect();

            if parts.len() == 9 {
                let ticket = Ticket {
                    id: parts[0].parse().unwrap_or(0),
                    name: parts[1].to_string(),
                    age: parts[2].parse().unwrap_or(0),
                    train_number: parts[3].parse().unwrap_or(0),
                    train_name: parts[4].to_string(),
                    source: parts[5].to_string(),
                    destination: parts[6].to_string(),
                    fare: parts[7].parse().unwrap_or(0.0),
                    payment_status: parts[8].to_string(),
                };

                tickets.push(ticket);
            }
        }
    }

    tickets
}

fn generate_refund_report(refunds: &Vec<Refund>) {

    println!("\n========== REFUND HISTORY REPORT ==========");

    if refunds.is_empty() {
        println!("No Refund Records Found!");
        return;
    }

    let mut total_refund = 0.0;

    for refund in refunds {

        println!("\nTicket ID: {}", refund.ticket_id);
        println!("Passenger Name: {}", refund.passenger_name);
        println!("Train Name: {}", refund.train_name);

        println!("Original Fare: Rs. {:.2}", refund.original_fare);

        println!(
            "Cancellation Charge: Rs. {:.2}",
            refund.cancellation_charge
        );

        println!("Refund Amount: Rs. {:.2}", refund.refund_amount);

        println!("Refund Status: {}", refund.refund_status);

        total_refund += refund.refund_amount;

        println!("--------------------------------------");
    }

    println!("Total Cancelled Tickets: {}", refunds.len());
    println!("Total Refund Amount: Rs. {:.2}", total_refund);

    println!("==========================================");
}

fn generate_refund_summary_file(refunds: &Vec<Refund>) {

    let mut file = std::fs::File::create("refund_summary_report.txt")
        .expect("Unable to create refund summary report");

    writeln!(file, "========== RAILX REFUND SUMMARY ==========").unwrap();

    let mut total_original_fare = 0.0;
    let mut total_cancellation_charge = 0.0;
    let mut total_refund = 0.0;

    for refund in refunds {

        writeln!(file, "\nTicket ID: {}", refund.ticket_id).unwrap();
        writeln!(file, "Passenger Name: {}", refund.passenger_name).unwrap();
        writeln!(file, "Train Name: {}", refund.train_name).unwrap();

        writeln!(file, "Original Fare: Rs. {:.2}", refund.original_fare).unwrap();

        writeln!(
            file,
            "Cancellation Charge: Rs. {:.2}",
            refund.cancellation_charge
        ).unwrap();

        writeln!(file, "Refund Amount: Rs. {:.2}", refund.refund_amount).unwrap();

        writeln!(file, "Refund Status: {}", refund.refund_status).unwrap();

        total_original_fare += refund.original_fare;
        total_cancellation_charge += refund.cancellation_charge;
        total_refund += refund.refund_amount;
    }

    writeln!(file, "\nTotal Cancelled Tickets: {}", refunds.len()).unwrap();

    writeln!(
        file,
        "Total Original Fare: Rs. {:.2}",
        total_original_fare
    ).unwrap();

    writeln!(
        file,
        "Total Cancellation Charges: Rs. {:.2}",
        total_cancellation_charge
    ).unwrap();

    writeln!(file, "Total Refund Amount: Rs. {:.2}", total_refund).unwrap();

    writeln!(file, "==========================================").unwrap();

    println!("\nRefund Summary Report Generated Successfully!");
    println!("File Name: refund_summary_report.txt");
}

fn save_waiting_list(waiting_list: &Vec<WaitingPassenger>) {

    let mut file = std::fs::File::create("waiting_list.txt")
        .expect("Unable to create waiting list file");

    for passenger in waiting_list {

        writeln!(
            file,
            "{},{},{},{}",
            passenger.name,
            passenger.age,
            passenger.train_number,
            passenger.train_name
        )
        .expect("Unable to save waiting passenger");
    }
}

fn load_waiting_list() -> Vec<WaitingPassenger> {

    let mut waiting_list = Vec::new();

    if let Ok(content) = std::fs::read_to_string("waiting_list.txt") {

        for line in content.lines() {

            let parts: Vec<&str> = line.split(',').collect();

            if parts.len() == 4 {

                let passenger = WaitingPassenger {
                    name: parts[0].to_string(),
                    age: parts[1].parse().unwrap_or(0),
                    train_number: parts[2].parse().unwrap_or(0),
                    train_name: parts[3].to_string(),
                };

                waiting_list.push(passenger);
            }
        }
    }

    waiting_list
}

fn update_tickets(tickets: &Vec<Ticket>) {
    use std::fs::File;

    let mut file = File::create("tickets.txt")
        .expect("Unable to update tickets");

    for ticket in tickets {
        writeln!(
            file,
            "{},{},{},{},{},{},{},{},{}",
            ticket.id,
            ticket.name,
            ticket.age,
            ticket.train_number,
            ticket.train_name,
            ticket.source,
            ticket.destination,
            ticket.fare,
            ticket.payment_status
        )
        .expect("Unable to write ticket");
    }
}

fn generate_ticket_report(tickets: &Vec<Ticket>) {
    let mut file = std::fs::File::create("ticket_report.txt")
        .expect("Unable to create report file");

    writeln!(file, "========== RAILX TICKET REPORT ==========").unwrap();

    for ticket in tickets {
        writeln!(file, "\nTicket ID: {}", ticket.id).unwrap();
        writeln!(file, "Passenger Name: {}", ticket.name).unwrap();
        writeln!(file, "Age: {}", ticket.age).unwrap();
        writeln!(file, "Train Number: {}", ticket.train_number).unwrap();
        writeln!(file, "Train Name: {}", ticket.train_name).unwrap();
        writeln!(file, "Source: {}", ticket.source).unwrap();
        writeln!(file, "Destination: {}", ticket.destination).unwrap();
        writeln!(file, "Fare: {}", ticket.fare).unwrap();
        writeln!(file, "Payment Status: {}", ticket.payment_status).unwrap();

        writeln!(file, "-----------------------------------------").unwrap();
    }

    println!("\nTicket report generated successfully!");
    println!("File name: ticket_report.txt");
}

fn generate_waiting_report(waiting_list: &Vec<WaitingPassenger>) {
    let mut file = std::fs::File::create("waiting_list_report.txt")
        .expect("Unable to create waiting list report");

    writeln!(file, "========== RAILX WAITING LIST REPORT ==========").unwrap();

    for (index, passenger) in waiting_list.iter().enumerate() {
        writeln!(file, "\nWaiting Number: {}", index + 1).unwrap();
        writeln!(file, "Passenger Name: {}", passenger.name).unwrap();
        writeln!(file, "Age: {}", passenger.age).unwrap();
        writeln!(file, "Train Number: {}", passenger.train_number).unwrap();
        writeln!(file, "Train Name: {}", passenger.train_name).unwrap();
        writeln!(file, "-----------------------------------------------").unwrap();
    }

    writeln!(file, "\nTotal Waiting Passengers: {}", waiting_list.len()).unwrap();

    println!("\nWaiting list report generated successfully!");
    println!("File name: waiting_list_report.txt");
}

fn validate_refund(refund: &Refund) -> bool {

    if refund.ticket_id == 0 {
        println!("Invalid Ticket ID!");
        return false;
    }

    if refund.original_fare <= 0.0 {
        println!("Invalid Original Fare!");
        return false;
    }

    if refund.cancellation_charge < 0.0
        || refund.cancellation_charge > refund.original_fare
    {
        println!("Invalid Cancellation Charge!");
        return false;
    }

    if refund.refund_amount < 0.0 {
        println!("Invalid Refund Amount!");
        return false;
    }

    let expected_refund =
        refund.original_fare - refund.cancellation_charge;

    if (refund.refund_amount - expected_refund).abs() > 0.01 {
        println!("Refund Amount Calculation Error!");
        return false;
    }

    true
}

fn refund_statistics_by_train(refunds: &Vec<Refund>) {

    println!("\n========== TRAIN-WISE REFUND STATISTICS ==========");

    if refunds.is_empty() {
        println!("No Refund Records Available!");
        return;
    }

    let mut train_names: Vec<String> = Vec::new();

    for refund in refunds {
        if !train_names.contains(&refund.train_name) {
            train_names.push(refund.train_name.clone());
        }
    }

    for train_name in &train_names {

        let train_refunds: Vec<&Refund> = refunds
            .iter()
            .filter(|refund| refund.train_name == *train_name)
            .collect();

        let total_cancelled = train_refunds.len();

        let total_original: f64 = train_refunds
            .iter()
            .map(|refund| refund.original_fare)
            .sum();

        let total_charges: f64 = train_refunds
            .iter()
            .map(|refund| refund.cancellation_charge)
            .sum();

        let total_refund: f64 = train_refunds
            .iter()
            .map(|refund| refund.refund_amount)
            .sum();

        println!("\nTrain Name: {}", train_name);
        println!("Cancelled Tickets: {}", total_cancelled);

        println!("Total Original Fare: Rs. {:.2}", total_original);

        println!("Total Cancellation Charges: Rs. {:.2}", total_charges);

        println!("Total Refund Amount: Rs. {:.2}", total_refund);

        println!("---------------------------------------------");
    }

    println!("==================================================");
}

fn overall_refund_summary(refunds: &Vec<Refund>) {

    println!("\n========== OVERALL REFUND SUMMARY ==========");

    if refunds.is_empty() {
        println!("No Refund Records Available!");
        return;
    }

    let total_cancelled = refunds.len();

    let total_original: f64 = refunds
        .iter()
        .map(|refund| refund.original_fare)
        .sum();

    let total_charges: f64 = refunds
        .iter()
        .map(|refund| refund.cancellation_charge)
        .sum();

    let total_refund: f64 = refunds
        .iter()
        .map(|refund| refund.refund_amount)
        .sum();

    let average_refund = total_refund / total_cancelled as f64;

    println!("Total Cancelled Tickets: {}", total_cancelled);

    println!("Total Original Fare: Rs. {:.2}", total_original);

    println!("Total Cancellation Charges: Rs. {:.2}", total_charges);

    println!("Total Refund Amount: Rs. {:.2}", total_refund);

    println!("Average Refund Per Ticket: Rs. {:.2}", average_refund);

    println!("============================================");
}


fn export_refund_report(refunds: &Vec<Refund>) {

    println!("\n========== EXPORT REFUND REPORT ==========");

    if refunds.is_empty() {
        println!("No Refund Records Available!");
        return;
    }

    let mut file = match File::create("refund_report.txt") {
        Ok(file) => file,
        Err(_) => {
            println!("Error Creating Refund Report!");
            return;
        }
    };

    let total_cancelled = refunds.len();

    let total_original: f64 = refunds
        .iter()
        .map(|refund| refund.original_fare)
        .sum();

    let total_charges: f64 = refunds
        .iter()
        .map(|refund| refund.cancellation_charge)
        .sum();

    let total_refund: f64 = refunds
        .iter()
        .map(|refund| refund.refund_amount)
        .sum();

    let average_refund = total_refund / total_cancelled as f64;

    writeln!(file, "========== RAILX REFUND REPORT ==========").unwrap();

    writeln!(file, "Total Cancelled Tickets: {}", total_cancelled).unwrap();

    writeln!(file, "Total Original Fare: Rs. {:.2}", total_original).unwrap();

    writeln!(file, "Total Cancellation Charges: Rs. {:.2}", total_charges).unwrap();

    writeln!(file, "Total Refund Amount: Rs. {:.2}", total_refund).unwrap();

    writeln!(file, "Average Refund: Rs. {:.2}", average_refund).unwrap();

    writeln!(file, "==========================================").unwrap();

    println!("Refund Report Exported Successfully!");
    println!("File Name: refund_report.txt");

}

// STEP 40 – GENERATE CANCELLATION RECEIPT

fn generate_cancellation_receipt(ticket: &Ticket, refund: &Refund) {

    let file_name = format!(
        "cancellation_receipt_{}.txt",
        ticket.id
    );

    let mut file = match File::create(&file_name) {
        Ok(file) => file,
        Err(_) => {
            println!("Unable to Create Cancellation Receipt!");
            return;
        }
    };

    writeln!(file, "========== RAILX CANCELLATION RECEIPT ==========").unwrap();

    writeln!(file, "Ticket ID          : {}", ticket.id).unwrap();

    writeln!(file, "Passenger Name     : {}", ticket.name).unwrap();

    writeln!(file, "Age                : {}", ticket.age).unwrap();

    writeln!(file, "Train Number       : {}", ticket.train_number).unwrap();

    writeln!(file, "Train Name         : {}", ticket.train_name).unwrap();

    writeln!(
        file,
        "Route              : {} -> {}",
        ticket.source,
        ticket.destination
    ).unwrap();

    writeln!(
        file,
        "Original Fare      : Rs. {:.2}",
        refund.original_fare
    ).unwrap();

    writeln!(
        file,
        "Cancellation Fee   : Rs. {:.2}",
        refund.cancellation_charge
    ).unwrap();

    writeln!(
        file,
        "Refund Amount      : Rs. {:.2}",
        refund.refund_amount
    ).unwrap();

    writeln!(
        file,
        "Refund Status      : {}",
        refund.refund_status
    ).unwrap();

    writeln!(file, "=================================================").unwrap();

    println!("\nCancellation Receipt Generated Successfully!");
    println!("File Name: {}", file_name);
}

// STEP 41 – PASSENGER BOOKING HISTORY

fn passenger_booking_history(tickets: &Vec<Ticket>, refunds: &Vec<Refund>) {
    println!("\n========== PASSENGER BOOKING HISTORY ==========");
    println!("Enter Passenger Name:");

    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        println!("Unable to read passenger name!");
        return;
    }
    let name = input.trim();
    if name.is_empty() {
        println!("Passenger name cannot be empty!");
        return;
    }

    let active: Vec<&Ticket> = tickets.iter()
        .filter(|t| t.name.eq_ignore_ascii_case(name))
        .collect();
    let cancelled: Vec<&Refund> = refunds.iter()
        .filter(|r| r.passenger_name.eq_ignore_ascii_case(name))
        .collect();

    if active.is_empty() && cancelled.is_empty() {
        println!("No booking history found for {}.", name);
        return;
    }

    println!("\nACTIVE BOOKINGS: {}", active.len());
    for t in &active {
        println!("\nTicket ID: {}", t.id);
        println!("Passenger: {} | Age: {}", t.name, t.age);
        println!("Train: {} ({})", t.train_name, t.train_number);
        println!("Route: {} -> {}", t.source, t.destination);
        println!("Fare: Rs. {:.2}", t.fare);
        println!("Payment: {}", t.payment_status);
    }

    println!("\nCANCELLED BOOKINGS: {}", cancelled.len());
    for r in &cancelled {
        println!("\nTicket ID: {}", r.ticket_id);
        println!("Passenger: {}", r.passenger_name);
        println!("Train: {}", r.train_name);
        println!("Original Fare: Rs. {:.2}", r.original_fare);
        println!("Cancellation Charge: Rs. {:.2}", r.cancellation_charge);
        println!("Refund Amount: Rs. {:.2}", r.refund_amount);
        println!("Refund Status: {}", r.refund_status);
    }

    println!("\nTotal Records: {}", active.len() + cancelled.len());
    println!("===============================================");
}

// STEP 42 – EXPORT PASSENGER BOOKING HISTORY

fn export_passenger_history(
    tickets: &Vec<Ticket>,
    refunds: &Vec<Refund>
) {
    println!("\n========== EXPORT PASSENGER HISTORY ==========");

    println!("Enter Passenger Name:");

    let mut name_input = String::new();

    if io::stdin().read_line(&mut name_input).is_err() {
        println!("Unable to Read Passenger Name!");
        return;
    }

    let name = name_input.trim();

    if name.is_empty() {
        println!("Passenger Name Cannot Be Empty!");
        return;
    }

    let active_tickets: Vec<&Ticket> = tickets
        .iter()
        .filter(|ticket| {
            ticket.name.eq_ignore_ascii_case(name)
        })
        .collect();

    let cancelled_tickets: Vec<&Refund> = refunds
        .iter()
        .filter(|refund| {
            refund.passenger_name.eq_ignore_ascii_case(name)
        })
        .collect();

    if active_tickets.is_empty() && cancelled_tickets.is_empty() {
        println!("No Booking History Found!");
        return;
    }

    let safe_name = name.replace(' ', "_");

    let file_name = format!(
        "passenger_history_{}.txt",
        safe_name
    );

    let mut file = match File::create(&file_name) {
        Ok(file) => file,
        Err(_) => {
            println!("Unable to Create History File!");
            return;
        }
    };

    writeln!(file, "========== RAILX PASSENGER HISTORY ==========").unwrap();

    writeln!(file, "Passenger Name: {}", name).unwrap();

    writeln!(file, "\n========== ACTIVE BOOKINGS ==========").unwrap();

    for ticket in &active_tickets {

        writeln!(file, "\nTicket ID: {}", ticket.id).unwrap();
        writeln!(file, "Passenger Name: {}", ticket.name).unwrap();
        writeln!(file, "Age: {}", ticket.age).unwrap();
        writeln!(file, "Train Number: {}", ticket.train_number).unwrap();
        writeln!(file, "Train Name: {}", ticket.train_name).unwrap();

        writeln!(
            file,
            "Route: {} -> {}",
            ticket.source,
            ticket.destination
        ).unwrap();

        writeln!(
            file,
            "Fare: Rs. {:.2}",
            ticket.fare
        ).unwrap();

        writeln!(
            file,
            "Payment Status: {}",
            ticket.payment_status
        ).unwrap();
    }

    writeln!(file, "\n========== CANCELLED BOOKINGS ==========").unwrap();

    for refund in &cancelled_tickets {

        writeln!(file, "\nTicket ID: {}", refund.ticket_id).unwrap();

        writeln!(
            file,
            "Passenger Name: {}",
            refund.passenger_name
        ).unwrap();

        writeln!(
            file,
            "Train Name: {}",
            refund.train_name
        ).unwrap();

        writeln!(
            file,
            "Original Fare: Rs. {:.2}",
            refund.original_fare
        ).unwrap();

        writeln!(
            file,
            "Cancellation Charge: Rs. {:.2}",
            refund.cancellation_charge
        ).unwrap();

        writeln!(
            file,
            "Refund Amount: Rs. {:.2}",
            refund.refund_amount
        ).unwrap();

        writeln!(
            file,
            "Refund Status: {}",
            refund.refund_status
        ).unwrap();
    }

    writeln!(file, "\n========== SUMMARY ==========").unwrap();

    writeln!(
        file,
        "Active Bookings: {}",
        active_tickets.len()
    ).unwrap();

    writeln!(
        file,
        "Cancelled Bookings: {}",
        cancelled_tickets.len()
    ).unwrap();

    writeln!(
        file,
        "Total Records: {}",
        active_tickets.len() + cancelled_tickets.len()
    ).unwrap();

    writeln!(file, "============================================").unwrap();

    println!("\nPassenger History Exported Successfully!");
    println!("File Name: {}", file_name);
}

// STEP 43 – EXPORT TRAIN-WISE PASSENGER LIST

fn export_train_passenger_list(
    tickets: &Vec<Ticket>,
    trains: &Vec<Train>
) {
    println!("\n========== TRAIN-WISE PASSENGER LIST ==========");

    println!("Enter Train Number:");

    let mut input = String::new();

    if io::stdin().read_line(&mut input).is_err() {
        println!("Unable to Read Train Number!");
        return;
    }

    let train_number: u32 = match input.trim().parse() {
        Ok(number) => number,
        Err(_) => {
            println!("Invalid Train Number!");
            return;
        }
    };

    let train = match trains.iter().find(|t| t.number == train_number) {
        Some(train) => train,
        None => {
            println!("Train Not Found!");
            return;
        }
    };

    let passengers: Vec<&Ticket> = tickets
        .iter()
        .filter(|ticket| ticket.train_number == train_number)
        .collect();

    if passengers.is_empty() {
        println!("No Passengers Booked on This Train!");
        return;
    }

    let file_name = format!("train_passengers_{}.txt", train_number);

    let mut file = match File::create(&file_name) {
        Ok(file) => file,
        Err(_) => {
            println!("Unable to Create Passenger List File!");
            return;
        }
    };

    writeln!(file, "========== RAILX TRAIN PASSENGER LIST ==========").unwrap();

    writeln!(file, "Train Number: {}", train.number).unwrap();
    writeln!(file, "Train Name: {}", train.name).unwrap();

    writeln!(
        file,
        "Route: {} -> {}",
        train.source,
        train.destination
    ).unwrap();

    writeln!(file, "\n========== PASSENGER DETAILS ==========").unwrap();

    for (index, ticket) in passengers.iter().enumerate() {
        writeln!(file, "\nPassenger Number: {}", index + 1).unwrap();
        writeln!(file, "Ticket ID: {}", ticket.id).unwrap();
        writeln!(file, "Passenger Name: {}", ticket.name).unwrap();
        writeln!(file, "Age: {}", ticket.age).unwrap();
        writeln!(file, "Fare: Rs. {:.2}", ticket.fare).unwrap();
        writeln!(file, "Payment Status: {}", ticket.payment_status).unwrap();
    }

    writeln!(file, "\n========== SUMMARY ==========").unwrap();
    writeln!(file, "Total Passengers: {}", passengers.len()).unwrap();

    writeln!(file, "===============================================").unwrap();

    println!("\nPassenger List Exported Successfully!");
    println!("File Name: {}", file_name);
    println!("Total Passengers: {}", passengers.len());
}

// STEP 44 – PAYMENT STATUS REPORT

fn payment_status_report(tickets: &Vec<Ticket>) {
    println!("\n========== PAYMENT STATUS REPORT ==========");

    if tickets.is_empty() {
        println!("No Booking Records Found!");
        return;
    }

    let file_name = "payment_status_report.txt";

    let mut file = match File::create(file_name) {
        Ok(file) => file,
        Err(_) => {
            println!("Unable to Create Payment Report!");
            return;
        }
    };

    let mut paid_count = 0;
    let mut pending_count = 0;
    let mut total_revenue = 0.0;

    writeln!(file, "========== RAILX PAYMENT STATUS REPORT ==========").unwrap();

    for ticket in tickets {
        writeln!(file, "\nTicket ID: {}", ticket.id).unwrap();
        writeln!(file, "Passenger Name: {}", ticket.name).unwrap();
        writeln!(file, "Train Number: {}", ticket.train_number).unwrap();
        writeln!(file, "Train Name: {}", ticket.train_name).unwrap();
        writeln!(file, "Fare: Rs. {:.2}", ticket.fare).unwrap();
        writeln!(file, "Payment Status: {}", ticket.payment_status).unwrap();

        if ticket.payment_status.to_lowercase().contains("successful") {
            paid_count += 1;
            total_revenue += ticket.fare;
        } else {
            pending_count += 1;
        }
    }

    writeln!(file, "\n========== PAYMENT SUMMARY ==========").unwrap();
    writeln!(file, "Total Tickets: {}", tickets.len()).unwrap();
    writeln!(file, "Paid Tickets: {}", paid_count).unwrap();
    writeln!(file, "Other Payment Status Tickets: {}", pending_count).unwrap();
    writeln!(file, "Total Paid Amount: Rs. {:.2}", total_revenue).unwrap();

    println!("\nPayment Status Report Generated Successfully!");
    println!("File Name: {}", file_name);
    println!("Total Tickets: {}", tickets.len());
    println!("Paid Tickets: {}", paid_count);
    println!("Other Payment Status Tickets: {}", pending_count);
    println!("Total Paid Amount: Rs. {:.2}", total_revenue);
}

// STEP 45 – GENERATE INDIVIDUAL PAYMENT RECEIPT

fn generate_payment_receipt(tickets: &Vec<Ticket>) {
    println!("\n========== PAYMENT RECEIPT ==========");

    println!("Enter Ticket ID:");

    let mut input = String::new();

    if io::stdin().read_line(&mut input).is_err() {
        println!("Unable to Read Ticket ID!");
        return;
    }

    let ticket_id: u32 = match input.trim().parse() {
        Ok(id) => id,
        Err(_) => {
            println!("Invalid Ticket ID!");
            return;
        }
    };

    let ticket = match tickets.iter().find(|t| t.id == ticket_id) {
        Some(ticket) => ticket,
        None => {
            println!("Ticket Not Found!");
            return;
        }
    };

    let file_name = format!("payment_receipt_{}.txt", ticket.id);

    let mut file = match File::create(&file_name) {
        Ok(file) => file,
        Err(_) => {
            println!("Unable to Create Payment Receipt!");
            return;
        }
    };

    writeln!(file, "========== RAILX PAYMENT RECEIPT ==========").unwrap();

    writeln!(file, "Ticket ID       : {}", ticket.id).unwrap();
    writeln!(file, "Passenger Name  : {}", ticket.name).unwrap();
    writeln!(file, "Passenger Age   : {}", ticket.age).unwrap();
    writeln!(file, "Train Number    : {}", ticket.train_number).unwrap();
    writeln!(file, "Train Name      : {}", ticket.train_name).unwrap();

    writeln!(
        file,
        "Route           : {} -> {}",
        ticket.source,
        ticket.destination
    ).unwrap();

    writeln!(file, "Ticket Fare     : Rs. {:.2}", ticket.fare).unwrap();

    writeln!(
        file,
        "Payment Status  : {}",
        ticket.payment_status
    ).unwrap();

    writeln!(file, "===========================================").unwrap();

    println!("\nPayment Receipt Generated Successfully!");
    println!("File Name: {}", file_name);
    println!("Passenger: {}", ticket.name);
    println!("Payment Status: {}", ticket.payment_status);
}

// STEP 46 – DAILY BOOKING REVENUE REPORT

fn daily_booking_revenue_report(tickets: &Vec<Ticket>) {
    println!("\n========== BOOKING REVENUE SUMMARY ==========");

    if tickets.is_empty() {
        println!("No Booking Records Found!");
        return;
    }

    let mut total_revenue = 0.0;
    let mut paid_count = 0;
    let mut other_count = 0;

    let file_name = "booking_revenue_summary.txt";

    let mut file = match File::create(file_name) {
        Ok(file) => file,
        Err(_) => {
            println!("Unable to Create Revenue Report!");
            return;
        }
    };

    writeln!(file, "========== RAILX BOOKING REVENUE SUMMARY ==========").unwrap();

    for ticket in tickets {
        writeln!(file, "\nTicket ID: {}", ticket.id).unwrap();
        writeln!(file, "Passenger: {}", ticket.name).unwrap();
        writeln!(file, "Train: {}", ticket.train_name).unwrap();
        writeln!(file, "Fare: Rs. {:.2}", ticket.fare).unwrap();
        writeln!(file, "Payment Status: {}", ticket.payment_status).unwrap();

        if ticket.payment_status.to_lowercase().contains("successful") {
            total_revenue += ticket.fare;
            paid_count += 1;
        } else {
            other_count += 1;
        }
    }

    writeln!(file, "\n========== REVENUE SUMMARY ==========").unwrap();
    writeln!(file, "Total Active Tickets: {}", tickets.len()).unwrap();
    writeln!(file, "Paid Tickets: {}", paid_count).unwrap();
    writeln!(file, "Other Payment Status Tickets: {}", other_count).unwrap();
    writeln!(file, "Total Revenue: Rs. {:.2}", total_revenue).unwrap();

    println!("Total Active Tickets: {}", tickets.len());
    println!("Paid Tickets: {}", paid_count);
    println!("Other Payment Status Tickets: {}", other_count);
    println!("Total Revenue: Rs. {:.2}", total_revenue);

    println!("\nRevenue Report Generated Successfully!");
    println!("File Name: {}", file_name);
}

// STEP 47 – EXPORT TRAIN SCHEDULE REPORT

fn export_train_schedule(trains: &Vec<Train>) {
    println!("\n========== TRAIN SCHEDULE REPORT ==========");

    if trains.is_empty() {
        println!("No Train Details Available!");
        return;
    }

    let file_name = "train_schedule_report.txt";

    let mut file = match File::create(file_name) {
        Ok(file) => file,
        Err(_) => {
            println!("Unable to Create Train Schedule Report!");
            return;
        }
    };

    writeln!(file, "========== RAILX TRAIN SCHEDULE ==========").unwrap();

    for (index, train) in trains.iter().enumerate() {
        writeln!(file, "\nTrain Number: {}", train.number).unwrap();
        writeln!(file, "Train Name: {}", train.name).unwrap();
        writeln!(
            file,
            "Route: {} -> {}",
            train.source,
            train.destination
        ).unwrap();
        writeln!(file, "Departure Time: {}", train.departure_time).unwrap();
        writeln!(file, "Arrival Time: {}", train.arrival_time).unwrap();
        writeln!(file, "Available Seats: {}", train.seats).unwrap();
        writeln!(file, "----------------------------------------").unwrap();

        println!("{}. {} ({})", index + 1, train.name, train.number);
    }

    writeln!(file, "\nTotal Trains: {}", trains.len()).unwrap();

    println!("\nTrain Schedule Exported Successfully!");
    println!("File Name: {}", file_name);
}

// STEP 48 – EXPORT TRAIN SEAT OCCUPANCY REPORT

fn export_seat_occupancy_report(
    tickets: &Vec<Ticket>,
    trains: &Vec<Train>
) {
    println!("\n========== SEAT OCCUPANCY REPORT ==========");

    if trains.is_empty() {
        println!("No Train Details Available!");
        return;
    }

    let file_name = "seat_occupancy_report.txt";

    let mut file = match File::create(file_name) {
        Ok(file) => file,
        Err(_) => {
            println!("Unable to Create Occupancy Report!");
            return;
        }
    };

    writeln!(
        file,
        "========== RAILX SEAT OCCUPANCY REPORT =========="
    ).unwrap();

    for train in trains {
        let booked_seats = tickets
            .iter()
            .filter(|ticket| ticket.train_number == train.number)
            .count();

        let total_seats = train.seats + booked_seats as u32;

        let occupancy = if total_seats > 0 {
            (booked_seats as f64 / total_seats as f64) * 100.0
        } else {
            0.0
        };

        writeln!(file, "\nTrain Number: {}", train.number).unwrap();
        writeln!(file, "Train Name: {}", train.name).unwrap();

        writeln!(
            file,
            "Route: {} -> {}",
            train.source,
            train.destination
        ).unwrap();

        writeln!(file, "Total Seats: {}", total_seats).unwrap();
        writeln!(file, "Booked Seats: {}", booked_seats).unwrap();
        writeln!(file, "Available Seats: {}", train.seats).unwrap();
        writeln!(file, "Occupancy: {:.2}%", occupancy).unwrap();

        writeln!(
            file,
            "------------------------------------------"
        ).unwrap();

        println!("\nTrain: {}", train.name);
        println!("Booked Seats: {}", booked_seats);
        println!("Available Seats: {}", train.seats);
        println!("Occupancy: {:.2}%", occupancy);
    }

    writeln!(
        file,
        "\n============================================"
    ).unwrap();

    println!("\nSeat Occupancy Report Exported Successfully!");
    println!("File Name: {}", file_name);
}

// STEP 49 – EXPORT TRAIN-WISE WAITING LIST REPORT

fn export_train_waiting_list(
    waiting_list: &Vec<WaitingPassenger>,
    trains: &Vec<Train>
) {
    println!("\n========== TRAIN-WISE WAITING LIST ==========");

    println!("Enter Train Number:");

    let mut input = String::new();

    if io::stdin().read_line(&mut input).is_err() {
        println!("Unable to Read Train Number!");
        return;
    }

    let train_number: u32 = match input.trim().parse() {
        Ok(number) => number,
        Err(_) => {
            println!("Invalid Train Number!");
            return;
        }
    };

    let train = match trains.iter().find(|t| t.number == train_number) {
        Some(train) => train,
        None => {
            println!("Train Not Found!");
            return;
        }
    };

    let passengers: Vec<&WaitingPassenger> = waiting_list
        .iter()
        .filter(|p| p.train_number == train_number)
        .collect();

    if passengers.is_empty() {
        println!("No Passengers in the Waiting List for This Train!");
        return;
    }

    let file_name = format!("waiting_list_train_{}.txt", train_number);

    let mut file = match File::create(&file_name) {
        Ok(file) => file,
        Err(_) => {
            println!("Unable to Create Waiting List Report!");
            return;
        }
    };

    writeln!(file, "========== RAILX WAITING LIST REPORT ==========").unwrap();

    writeln!(file, "Train Number: {}", train.number).unwrap();
    writeln!(file, "Train Name: {}", train.name).unwrap();

    writeln!(
        file,
        "Route: {} -> {}",
        train.source,
        train.destination
    ).unwrap();

    writeln!(file, "\n========== WAITING PASSENGERS ==========").unwrap();

    for (index, passenger) in passengers.iter().enumerate() {
        writeln!(file, "\nWaiting Number: {}", index + 1).unwrap();
        writeln!(file, "Passenger Name: {}", passenger.name).unwrap();
        writeln!(file, "Passenger Age: {}", passenger.age).unwrap();
        writeln!(file, "Train Number: {}", passenger.train_number).unwrap();
        writeln!(file, "Train Name: {}", passenger.train_name).unwrap();
    }

    writeln!(file, "\nTotal Waiting Passengers: {}", passengers.len()).unwrap();

    println!("\nWaiting List Report Exported Successfully!");
    println!("Train Name: {}", train.name);
    println!("Total Waiting Passengers: {}", passengers.len());
    println!("File Name: {}", file_name);
}

// STEP 50 – SEARCH WAITING PASSENGER BY NAME

fn search_waiting_passenger(waiting_list: &Vec<WaitingPassenger>) {
    println!("\n========== SEARCH WAITING PASSENGER ==========");

    println!("Enter Passenger Name:");

    let mut input = String::new();

    if io::stdin().read_line(&mut input).is_err() {
        println!("Unable to Read Passenger Name!");
        return;
    }

    let search_name = input.trim();

    if search_name.is_empty() {
        println!("Passenger Name Cannot Be Empty!");
        return;
    }

    let mut found = false;
    let mut count = 0;

    for (index, passenger) in waiting_list.iter().enumerate() {
        if passenger.name.eq_ignore_ascii_case(search_name) {
            count += 1;
            found = true;

            println!("\n--------------------------------");
            println!("Waiting Number: {}", index + 1);
            println!("Passenger Name: {}", passenger.name);
            println!("Passenger Age: {}", passenger.age);
            println!("Train Number: {}", passenger.train_number);
            println!("Train Name: {}", passenger.train_name);
            println!("--------------------------------");
        }
    }

    if found {
        println!("\nSearch Completed Successfully!");
        println!("Total Matching Records: {}", count);
    } else {
        println!("\nPassenger Not Found in Waiting List!");
    }
}

// STEP 51 – REMOVE PASSENGER FROM WAITING LIST

fn remove_waiting_passenger(
    waiting_list: &mut Vec<WaitingPassenger>
) {
    println!("\n========== REMOVE WAITING PASSENGER ==========");

    println!("Enter Passenger Name:");

    let mut name_input = String::new();

    if io::stdin().read_line(&mut name_input).is_err() {
        println!("Unable to Read Passenger Name!");
        return;
    }

    let name = name_input.trim();

    if name.is_empty() {
        println!("Passenger Name Cannot Be Empty!");
        return;
    }

    println!("Enter Train Number:");

    let mut train_input = String::new();

    if io::stdin().read_line(&mut train_input).is_err() {
        println!("Unable to Read Train Number!");
        return;
    }

    let train_number: u32 = match train_input.trim().parse() {
        Ok(number) => number,
        Err(_) => {
            println!("Invalid Train Number!");
            return;
        }
    };

    let position = waiting_list.iter().position(|passenger| {
        passenger.name.eq_ignore_ascii_case(name)
            && passenger.train_number == train_number
    });

    match position {
        Some(index) => {
            let removed = waiting_list.remove(index);

            save_waiting_list(waiting_list);

            println!("\nPassenger Removed Successfully!");
            println!("Passenger Name: {}", removed.name);
            println!("Train Number: {}", removed.train_number);
            println!("Train Name: {}", removed.train_name);
        }

        None => {
            println!("\nPassenger Not Found in This Train's Waiting List!");
        }
    }
}

fn main() {
    let mut tickets: Vec<Ticket> = load_tickets();
    let mut waiting_list: Vec<WaitingPassenger> = load_waiting_list();
    let mut refunds: Vec<Refund> = load_refunds();
    let mut ticket_id = tickets.iter()
        .map(|ticket| ticket.id)
        .chain(refunds.iter().map(|refund| refund.ticket_id))
        .max()
        .unwrap_or(0) + 1;

    let mut trains = vec![
        Train {
            number: 12674,
            name: String::from("Cheran Express"),
            source: String::from("Coimbatore"),
            destination: String::from("Chennai"),
            seats: 100,
            departure_time: String::from("06:00 AM"),
            arrival_time: String::from("02:00 PM"),
            fare: 350.0,
        },
        Train {
            number: 12675,
            name: String::from("Kovai Express"),
            source: String::from("Coimbatore"),
            destination: String::from("Chennai"),
            seats: 80,
            departure_time: String::from("07:15 AM"),
            arrival_time: String::from("03:30 PM"),
            fare: 300.0,
        },
        Train {
            number: 12678,
            name: String::from("Intercity Express"),
            source: String::from("Erode"),
            destination: String::from("Chennai"),
            seats: 60,
            departure_time: String::from("08:30 AM"),
            arrival_time: String::from("01:30 PM"),
            fare: 200.0,
        },
        Train {
            number: 12680,
            name: String::from("Kovai Night Express"),
            source: String::from("Coimbatore"),
            destination: String::from("Chennai"),
            seats: 90,
            departure_time: String::from("09:00 PM"),
            arrival_time: String::from("05:30 AM"),
            fare: 400.0,
        },
        Train {
            number: 12681,
            name: String::from("Nilgiri Express"),
            source: String::from("Coimbatore"),
            destination: String::from("Mettupalayam"),
            seats: 70,
            departure_time: String::from("06:45 AM"),
            arrival_time: String::from("08:15 AM"),
            fare: 150.0,
        },
        Train {
            number: 12682,
            name: String::from("Erode Chennai Express"),
            source: String::from("Erode"),
            destination: String::from("Chennai"),
            seats: 75,
            departure_time: String::from("10:00 PM"),
            arrival_time: String::from("06:00 AM"),
            fare: 280.0,
        },
        Train {
            number: 12683,
            name: String::from("Madurai Intercity"),
            source: String::from("Coimbatore"),
            destination: String::from("Madurai"),
            seats: 65,
            departure_time: String::from("07:00 AM"),
            arrival_time: String::from("01:00 PM"),
            fare: 320.0,
        },
        Train {
            number: 12684,
            name: String::from("Salem Passenger Express"),
            source: String::from("Erode"),
            destination: String::from("Salem"),
            seats: 55,
            departure_time: String::from("09:15 AM"),
            arrival_time: String::from("11:00 AM"),
            fare: 120.0,
        },
    ];

    // Restore booked seats from saved tickets
for ticket in &tickets {
    if let Some(train) = trains.iter_mut()
        .find(|train| train.number == ticket.train_number)
    {
        if train.seats > 0 {
            train.seats -= 1;
        }
    }
}

    loop {
        println!("\n====================================");
        println!("          WELCOME TO RAILX - SMART RAILWAY MANAGEMENT SYSTEM        ");
        println!("       RAILWAY MANAGEMENT SYSTEM");
        println!("====================================");

        println!("1. Book Ticket / Group Booking (1-5 Passengers)");
        println!("2. View Tickets");
        println!("3. Cancel Ticket");
        println!("4. View Trains");
        println!("5. Search Ticket");
        println!("6. Search Ticket by Passenger Name");
        println!("7. Search Ticket by Route");
        println!("8. View Waiting List");
        println!("9. View Revenue Report");
        println!("10. Train-Wise Boooking Report");
        println!("11. Train Seat Occupancy Report");
        println!("12. Generate Ticket Report");
        println!("13. Generate Waiting List Report");
        println!("14. Refund History Report");
        println!("15. Search Refund by Ticket ID");
        println!("16. Total Refund Summary");
        println!("17. Generate Refund Summary File");
        println!("18. Train-Wise Refund Statistics");
        println!("19. Overall Refund Summary");
        println!("20. Export Refund Report");
        println!("21. Passenger Booking History");
        println!("22. Export Passenger Booking History");
        println!("23. Export Train-wise Passenger List");
        println!("24. Payment Status Report");
        println!("25. Generate Individual Payment Receipt");
        println!("26. Booking Revenue Summary");
        println!("27. Export Train Schedule");
        println!("28. Export Seat Occupancy Report");
        println!("29. Export Train-wise Waiting List");
        println!("30. Search Waiting Passenger by Name");
        println!("31. Remove Passenger from Waiting List");
        println!("32. Exit");
        println!("====================================");
        println!("Enter your choice:");

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {

            // 1. BOOK TICKET (GROUP BOOKING: 1 TO 5 PASSENGERS)
            "1" => {
                println!("\n========== TICKET / GROUP BOOKING ==========");
                println!("\nAvailable Trains:");
                for train in &trains {
                    println!("\nTrain Number: {}", train.number);
                    println!("Train Name: {}", train.name);
                    println!("Route: {} to {}", train.source, train.destination);
                    println!("Departure: {} | Arrival: {}", train.departure_time, train.arrival_time);
                    println!("Available Seats: {}", train.seats);
                    println!("Fare per passenger: Rs. {:.2}", train.fare);
                }

                println!("\nEnter Train Number:");
                let mut number_input = String::new();
                io::stdin().read_line(&mut number_input).unwrap();
                let train_number: u32 = number_input.trim().parse().unwrap_or(0);
                let Some(train_index) = trains.iter().position(|t| t.number == train_number) else {
                    println!("Invalid Train Number!");
                    continue;
                };

                println!("How many passengers? (1 to 5):");
                let mut count_input = String::new();
                io::stdin().read_line(&mut count_input).unwrap();
                let passenger_count: usize = count_input.trim().parse().unwrap_or(0);
                if !(1..=5).contains(&passenger_count) {
                    println!("Invalid passenger count. Group booking allows 1 to 5 passengers.");
                    continue;
                }

                if trains[train_index].seats < passenger_count as u32 {
                    println!("Not enough seats for the complete group.");
                    println!("Requested: {} | Available: {}", passenger_count, trains[train_index].seats);
                    println!("No tickets were booked. Please choose another train or reduce passenger count.");
                    continue;
                }

                let mut passengers: Vec<(String, u32)> = Vec::new();
                let mut invalid_group = false;
                for passenger_no in 1..=passenger_count {
                    println!("\nPassenger {} name:", passenger_no);
                    let mut name_input = String::new();
                    io::stdin().read_line(&mut name_input).unwrap();
                    let name = name_input.trim().to_string();
                    let letters = name.chars().filter(|c| c.is_alphabetic()).count();
                    if letters < 3 || !name.chars().all(|c| c.is_alphabetic() || c.is_whitespace()) {
                        println!("Invalid name. Use at least 3 letters; only letters and spaces are allowed.");
                        invalid_group = true;
                        break;
                    }
                    let duplicate_in_group = passengers.iter().any(|(n, _)| n.eq_ignore_ascii_case(&name));
                    let already_booked = tickets.iter().any(|t| t.train_number == train_number && t.name.eq_ignore_ascii_case(&name));
                    if duplicate_in_group || already_booked {
                        println!("Duplicate passenger name for this train: {}", name);
                        invalid_group = true;
                        break;
                    }

                    println!("Passenger {} age:", passenger_no);
                    let mut age_input = String::new();
                    io::stdin().read_line(&mut age_input).unwrap();
                    let age: u32 = age_input.trim().parse().unwrap_or(0);
                    if !(1..=120).contains(&age) {
                        println!("Invalid age. Enter an age between 1 and 120.");
                        invalid_group = true;
                        break;
                    }
                    passengers.push((name, age));
                }
                if invalid_group || passengers.len() != passenger_count {
                    println!("Group booking cancelled. No tickets were created.");
                    continue;
                }

                let train_name = trains[train_index].name.clone();
                let source = trains[train_index].source.clone();
                let destination = trains[train_index].destination.clone();
                let fare = trains[train_index].fare;
                let total_fare = fare * passenger_count as f64;
                println!("\n========== GROUP FARE DETAILS ==========");
                println!("Train: {} ({})", train_name, train_number);
                println!("Passengers: {}", passenger_count);
                println!("Fare per passenger: Rs. {:.2}", fare);
                println!("Total fare: Rs. {:.2}", total_fare);
                println!("\nPayment Method: 1. UPI  2. Debit Card  3. Credit Card");
                let mut payment = String::new();
                io::stdin().read_line(&mut payment).unwrap();
                let payment_status = match payment.trim() {
                    "1" => "UPI - Successful",
                    "2" => "Debit Card - Successful",
                    "3" => "Credit Card - Successful",
                    _ => {
                        println!("Invalid payment method. No tickets were booked.");
                        continue;
                    }
                };

                // Save one ticket per passenger, after validating the whole group.
                for (name, age) in passengers {
                    let ticket = Ticket {
                        id: ticket_id,
                        name,
                        age,
                        train_number,
                        train_name: train_name.clone(),
                        source: source.clone(),
                        destination: destination.clone(),
                        fare,
                        payment_status: payment_status.to_string(),
                    };
                    save_ticket(&ticket);
                    println!("Ticket ID: {} | Passenger: {} | Fare: Rs. {:.2}", ticket.id, ticket.name, ticket.fare);
                    tickets.push(ticket);
                    ticket_id += 1;
                }
                trains[train_index].seats -= passenger_count as u32;
                update_tickets(&tickets);
                println!("\nGROUP BOOKING CONFIRMED SUCCESSFULLY!");
                println!("Total passengers: {}", passenger_count);
                println!("Total amount paid: Rs. {:.2}", total_fare);
                println!("Remaining seats: {}", trains[train_index].seats);
                println!("Each passenger has an individual ticket ID.");
            }

            // 2. VIEW TICKETS
            "2" => {
                println!("\n========== BOOKED TICKETS ==========");

                if tickets.is_empty() {
                    println!("No tickets booked yet!");
                } else {
                    for ticket in &tickets {

                        println!("\nTicket ID: {}", ticket.id);
                        println!("Passenger Name: {}", ticket.name);
                        println!("Age: {}", ticket.age);
                        println!("Train Number: {}", ticket.train_number);
                        println!("Train Name: {}", ticket.train_name);
                        println!("Source: {}", ticket.source);
                        println!("Destination: {}", ticket.destination);
                        println!("Fare: Rs. {:.2}", ticket.fare);
                        println!("Payment Status: {}", ticket.payment_status);

                        println!("--------------------------------");
                    }
                }
            }

            // 3. CANCEL TICKET
            "3" => {
                println!("\n========== CANCEL TICKET ==========");

                if tickets.is_empty() {
                    println!("No tickets available!");
                    continue;
                }

                println!("Enter Ticket ID:");

                let mut id = String::new();
                io::stdin().read_line(&mut id).unwrap();

                let id: u32 = id.trim().parse().unwrap_or(0);

                let position = tickets.iter()
                    .position(|ticket| ticket.id == id);

                match position {

                    Some(index) => {

    let cancelled_ticket = tickets[index].clone();

        // REFUND CALCULATION

    let original_fare = cancelled_ticket.fare;
    let cancellation_charge = original_fare * 0.20;
    let refund_amount = original_fare - cancellation_charge;

    let refund = Refund {
    ticket_id: cancelled_ticket.id,
    passenger_name: cancelled_ticket.name.clone(),
    train_name: cancelled_ticket.train_name.clone(),
    original_fare,
    cancellation_charge,
    refund_amount,
    refund_status: String::from("Successfully Processed"),
};

if validate_refund(&refund) {

    // Remove the ticket only after the refund data passes validation.
    tickets.remove(index);
    save_refund(&refund);

    // Generate cancellation receipt
    generate_cancellation_receipt(&cancelled_ticket, &refund);

    refunds.push(refund);

    println!("Refund Record Saved Successfully!");

} else {

    println!("Refund Record Could Not Be Saved! Ticket cancellation was stopped.");
    continue;

}


    println!("\n========== REFUND DETAILS ==========");
    println!("Original Fare: Rs. {:.2}", original_fare);
    println!("Cancellation Charge: Rs. {:.2}", cancellation_charge);
    println!("Refund Amount: Rs. {:.2}", refund_amount);
    println!("====================================");

    println!("\nTicket Cancelled Successfully!");
    println!("Ticket ID: {}", id);

    // Restore available seat
    if let Some(train) = trains.iter_mut()
        .find(|train| train.number == cancelled_ticket.train_number)
    {
        train.seats += 1;
    }

    println!("Available Seat Restored!");

    // Find first waiting passenger for this train
    let waiting_position = waiting_list.iter()
        .position(|passenger|
            passenger.train_number == cancelled_ticket.train_number
        );

    if let Some(waiting_index) = waiting_position {

        let passenger = waiting_list.remove(waiting_index);

                save_waiting_list(&waiting_list);

        // Read the train details before taking a mutable borrow.
        let (fare, source, destination) = trains.iter()
            .find(|available_train| available_train.number == passenger.train_number)
            .map(|available_train| (
                available_train.fare,
                available_train.source.clone(),
                available_train.destination.clone(),
            ))
            .unwrap_or((0.0, String::new(), String::new()));

        // Now update the available seat count.
        if let Some(train) = trains.iter_mut()
            .find(|train| train.number == passenger.train_number)
        {
            train.seats = train.seats.saturating_sub(1);
        }

        let new_ticket = Ticket {
            id: ticket_id,
            name: passenger.name,
            age: passenger.age,
            train_number: passenger.train_number,
            train_name: passenger.train_name,
            source,
            destination,
            fare,
            payment_status: String::from("Waiting List - Promoted"),
        };

        save_ticket(&new_ticket);

        println!("\n================================");
        println!("   WAITING PASSENGER PROMOTED");
        println!("================================");
        println!("New Ticket ID: {}", new_ticket.id);
        println!("Passenger: {}", new_ticket.name);
        println!("Train: {}", new_ticket.train_name);
        println!("Status: Confirmed");
        println!("================================");

        tickets.push(new_ticket);

        ticket_id += 1;
    }

    // Save updated confirmed tickets
    update_tickets(&tickets);
}

                    None => {
                        println!("Ticket ID Not Found!");
                    }
                }
            }

            // 4. VIEW TRAINS
            "4" => {
                println!("\n========== AVAILABLE TRAINS ==========");

                for train in &trains {

                    println!("\nTrain Number: {}", train.number);
                    println!("Train Name: {}", train.name);
                    println!("Source: {}", train.source);
                    println!("Destination: {}", train.destination);println!("Departure Time: {}", train.departure_time);
                    println!("Arrival Time: {}", train.arrival_time);

                    println!("Available Seats: {}", train.seats);

                    println!("--------------------------------");
                }
            }

            // 5. SEARCH TICKET
            "5" => {
                println!("\n========== SEARCH TICKET ==========");

                println!("Enter Ticket ID:");

                let mut id = String::new();
                io::stdin().read_line(&mut id).unwrap();

                let id: u32 = id.trim().parse().unwrap_or(0);

                match tickets.iter().find(|ticket| ticket.id == id) {

                    Some(ticket) => {

                        println!("\nTicket Found!");

                        println!("Ticket ID: {}", ticket.id);
                        println!("Passenger Name: {}", ticket.name);
                        println!("Age: {}", ticket.age);
                        println!("Train Number: {}", ticket.train_number);
                        println!("Train Name: {}", ticket.train_name);
                        println!("Source: {}", ticket.source);
                        println!("Destination: {}", ticket.destination);
                        println!("Fare: Rs. {:.2}", ticket.fare);
                        println!("Payment Status: {}", ticket.payment_status);
                    }

                    None => {
                        println!("Ticket Not Found!");
                    }
                }
            }
            // 6. SEARCH TICKET BY PASSENGER NAME
"6" => {
    println!("\n========== SEARCH BY PASSENGER NAME ==========");

    println!("Enter Passenger Name:");

    let mut name = String::new();
    io::stdin().read_line(&mut name).unwrap();

    let name = name.trim().to_lowercase();

    let mut found = false;

    for ticket in &tickets {
        if ticket.name.to_lowercase() == name {

            println!("\nTicket Found!");

            println!("Ticket ID: {}", ticket.id);
            println!("Passenger Name: {}", ticket.name);
            println!("Age: {}", ticket.age);
            println!("Train Number: {}", ticket.train_number);
            println!("Train Name: {}", ticket.train_name);
            println!("Source: {}", ticket.source);
            println!("Destination: {}", ticket.destination);
            println!("Fare: Rs. {:.2}", ticket.fare);
            println!("Payment Status: {}", ticket.payment_status);

            found = true;
        }
    }

    if !found {
        println!("No Ticket Found for this Passenger!");
    }
}

// 7. SEARCH TRAINS BY ROUTE
"7" => {
    println!("\n========== SEARCH TRAINS BY ROUTE ==========");

    println!("Enter Source:");

    let mut source = String::new();
    io::stdin().read_line(&mut source).unwrap();

    println!("Enter Destination:");

    let mut destination = String::new();
    io::stdin().read_line(&mut destination).unwrap();

    let source = source.trim().to_lowercase();
    let destination = destination.trim().to_lowercase();

    let mut found = false;

    for train in &trains {
        if train.source.to_lowercase() == source
            && train.destination.to_lowercase() == destination
        {
            println!("\nTrain Found!");

            println!("Train Number: {}", train.number);
            println!("Train Name: {}", train.name);
            println!("Source: {}", train.source);
            println!("Destination: {}", train.destination);
            println!("Departure Time: {}", train.departure_time);
            println!("Arrival Time: {}", train.arrival_time);
            println!("Available Seats: {}", train.seats);

            found = true;
        }
    }

    if !found {
        println!("\nNo Trains Available for This Route!");
    }
}

// 8. VIEW WAITING LIST
"8" => {
    println!("\n========== WAITING LIST ==========");

    if waiting_list.is_empty() {
        println!("No Passengers in Waiting List!");
    } else {
        for (index, passenger) in waiting_list.iter().enumerate() {
            println!("\nWaiting Number: {}", index + 1);
            println!("Passenger Name: {}", passenger.name);
            println!("Age: {}", passenger.age);
            println!("Train Number: {}", passenger.train_number);
            println!("Train Name: {}", passenger.train_name);
        }
    }
}

"9" => {
    println!("\n================================");
    println!("       REVENUE REPORT");
    println!("================================");

    let total_tickets = tickets.len();

    let total_revenue: f64 = tickets
        .iter()
        .map(|ticket| ticket.fare)
        .sum();

    println!("Total Tickets Booked: {}", total_tickets);
    println!("Total Revenue: Rs. {:.2}", total_revenue);

    println!("================================");
}

"10" => {
    println!("\n====================================");
    println!("       TRAIN-WISE BOOKING REPORT");
    println!("====================================");

    for train in &trains {
        let booking_count = tickets
            .iter()
            .filter(|ticket| ticket.train_number == train.number)
            .count();

        println!("\nTrain Number: {}", train.number);
        println!("Train Name: {}", train.name);
        println!("Total Bookings: {}", booking_count);
        println!("Available Seats: {}", train.seats);
    }

    println!("\n====================================");
}

"11" => {
    println!("\n====================================");
    println!("       SEAT OCCUPANCY REPORT");
    println!("====================================");

    for train in &trains {
        let booked_seats = tickets
            .iter()
            .filter(|ticket| ticket.train_number == train.number)
            .count();

                    let total_seats = train.seats as f64 + booked_seats as f64;

                    let occupancy = if total_seats > 0.0 {
                        (booked_seats as f64 / total_seats) * 100.0
                    } else {
                        0.0
                    };

                    println!("\nTrain Number: {}", train.number);
                    println!("Train Name: {}", train.name);
                    println!("Booked Seats: {}", booked_seats);
                    println!("Available Seats: {}", train.seats);
                    println!("Occupancy: {:.2}%", occupancy);
                }

                println!("\n====================================");
            }

            "12" => {
                generate_ticket_report(&tickets);
            }

            "13" => {
                generate_waiting_report(&waiting_list);
            }
            "14" => {
                generate_refund_report(&refunds);
            }

            "15" => {
    println!("\n========== SEARCH REFUND ==========");

    println!("Enter Ticket ID:");

    let mut id = String::new();
    io::stdin().read_line(&mut id).unwrap();

    let id: u32 = id.trim().parse().unwrap_or(0);

    match refunds.iter().find(|refund| refund.ticket_id == id) {

        Some(refund) => {
            println!("\nRefund Record Found!");

            println!("Ticket ID: {}", refund.ticket_id);
            println!("Passenger Name: {}", refund.passenger_name);
            println!("Train Name: {}", refund.train_name);

            println!("Original Fare: Rs. {:.2}", refund.original_fare);

            println!(
                "Cancellation Charge: Rs. {:.2}",
                refund.cancellation_charge
            );

            println!("Refund Amount: Rs. {:.2}", refund.refund_amount);

            println!("Refund Status: {}", refund.refund_status);
        }

        None => {
            println!("Refund Record Not Found!");
        }
    }
}

"16" => {
    println!("\n========== TOTAL REFUND SUMMARY ==========");

    let total_cancelled = refunds.len();

    let total_original_fare: f64 = refunds
        .iter()
        .map(|refund| refund.original_fare)
        .sum();

    let total_cancellation_charge: f64 = refunds
        .iter()
        .map(|refund| refund.cancellation_charge)
        .sum();

    let total_refund: f64 = refunds
        .iter()
        .map(|refund| refund.refund_amount)
        .sum();

    println!("Total Cancelled Tickets: {}", total_cancelled);

    println!(
        "Total Original Fare: Rs. {:.2}",
        total_original_fare
    );

    println!(
        "Total Cancellation Charges: Rs. {:.2}",
        total_cancellation_charge
    );

    println!(
        "Total Refund Amount: Rs. {:.2}",
        total_refund
    );

    println!("==========================================");
}

"17" => {
    generate_refund_summary_file(&refunds);
}

"18" => {
    refund_statistics_by_train(&refunds);
}

"19" => {
    overall_refund_summary(&refunds);
}

"20" => {
    export_refund_report(&refunds);
}

"21" => {
    passenger_booking_history(&tickets, &refunds);
}

// 23. EXPORT PASSENGER BOOKING HISTORY

"22" => {
    export_passenger_history(&tickets, &refunds);
}

// 24. EXPORT TRAIN-WISE PASSENGER LIST
"23" => {
    export_train_passenger_list(&tickets, &trains);
}

// 25. PAYMENT STATUS REPORT
"24" => {
    payment_status_report(&tickets);
}

// 26. GENERATE INDIVIDUAL PAYMENT RECEIPT
"25" => {
    generate_payment_receipt(&tickets);
}

// 27. DAILY BOOKING REVENUE REPORT
"26" => {
    daily_booking_revenue_report(&tickets);
}

// 28. EXPORT TRAIN SCHEDULE
"27" => {
    export_train_schedule(&trains);
}

// 29. EXPORT SEAT OCCUPANCY REPORT
"28" => {
    export_seat_occupancy_report(&tickets, &trains);
}

// 30. EXPORT TRAIN-WISE WAITING LIST
"29" => {
    export_train_waiting_list(&waiting_list, &trains);
}

// 31. SEARCH WAITING PASSENGER BY NAME
"30" => {
    search_waiting_passenger(&waiting_list);
}

// 32. REMOVE PASSENGER FROM WAITING LIST
"31" => {
    remove_waiting_passenger(&mut waiting_list);
}

            // 32. EXIT
            "32" => {
                println!("\nThank you for using RAILX!");
                println!("Have a safe journey!");
                break;
            }
            _ => {
                println!("\nInvalid Choice! Please try again.");
            }
        }
    }
}