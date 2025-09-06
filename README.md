# anchor-voting-janeckova

The Janeckovy voting system in Anchor. It's fun implementation.

## Overview

This project implements a Solana-based voting system using the Anchor framework. The system allows for the creation of vote sessions, registration of parties, registration of voters, and casting votes per party.

## Features

- **Vote Creation**: Anyone can create a voting state and become the voting owner
- **Authority Transfer**: Two-step authority transfer procedure for voting owner role
- **Three-Phase System**: Registration, Voting, and Results phases
- **Party Registration**: Only the voting owner can register parties during the Registration phase
- **Voter Registration**: Voters register for a specific vote session
- **Time-Restricted Phases**:
  - Registration phase lasts at least 24 hours
  - Voting phase starts when initiated by the voting owner
  - Voting phase lasts 7 days after it starts
- **Voting Mechanism**: Cast votes with specific rules:
  - Voters can cast up to 2 positive votes
  - After casting 2 positive votes, voters can cast 1 negative vote
  - Each party can receive only 1 vote (positive or negative) from any given voter
- **Live Results**: Vote results are visible in real-time
- **Time Tracking**: Everyone can see the estimated time to the end of the voting phase (in seconds)

## Core Components

### Voter
A voter is a regular Solana account. The app makes the voter eligible for voting by creating a voter votes account associated with the given voter and the voting state.

### Voting State
A voting state is an account created by anyone. Creator of the voting state is the voting owner. For security, it is required that the voting owner role can be transferred to another account, using the two-step authority transfer procedure. A voting state has multiple phases to keep the voting fair for everyone.

### Party
A party is an account associated with the voting state. A party creation has to be accepted by the voting owner.

## Program Structure

The program consists of the following main components:

- **VoteState**: Tracks information about a voting event, including phases, authority, start/end times
- **PartyState**: Tracks information about a party, including positive and negative vote counts
- **VoterState**: Tracks information about a voter, including their vote counts
- **VoterVotedFor**: Tracks which party a voter has voted for

## PDA Explained

The program uses several PDAs (Program Derived Addresses) to manage different aspects of the voting system:

1. **VoteState PDA**
   - Seeds: `["vote", vote_id]`
   - Used to store information about a specific voting session
   - Created during vote registration

2. **PartyState PDA**
   - Seeds: `["party", vote_state.key(), party_id]`
   - Used to track party-specific information within a voting session
   - Created when a party registers for a vote

3. **VoterState PDA**
   - Seeds: `["voter", vote_state.key(), voter.key()]`
   - Used to track voter-specific counts
   - Created when a voter registers for a vote

4. **VoterVotedFor PDA**
   - Seeds: `["voter_voted_for", vote_state.key(), voter.key(), party_id]`
   - Used to track which parties a voter has voted for
   - Created when a voter casts a vote for a specific party

Each PDA is deterministically derived using these seeds with the program ID.
