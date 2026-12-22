I want a few things, first a reader would be nice. I can annotate, make notes.

I want a component that can make pre quizzes and post quizzes based on the current reading

then I need a notes section that I can reivew. 

I think the notes should be a hamburger popout menu in the reader 

I want to be able to highlight important sections

Then I need a workspaces section for deliberate practice


I should come up with the client journey or whatevr it's called. 


When signed in you can go to workspaces. each workspace is a subject you are studying. Each workspace have notes a subject reader to highlight. before each reading there is a prequiz and after each quiz there is a post quiz. (I need to review the material to see if you should review after each question or at the end of all the questions. ). I don't think quizes should have hint buttons.

First attempt:
upload text -> save text to a file -> serve properly formatted text in front end. 

Second attempt: Call LLM api -> generate plaintext pretest + posttest questions and answers -> save questions and answer key to file

then I'd need to validate those answers with answer key, create pretest and post-test displays probably make the test questions into a tool for LLM to call. and then build tests from test quesions, handle authentication + USER knowledge base partiioning, note section, Database, Maybe RAG etc...   



#[component]
fn quiz_components() {
    // short answer
    // multiple choice radio buttons
    // multiple choice multiple answers
}

// combines question components to create a quiz
fn quiz_builder(){

}
#[component]
fn short_answer_component(/*question:string, or a &question struct */){
    //question
}


#[component]
fn single_answer_multiple_choice() {}

#[component]
fn multi_answer_multi_choice() {
    //len(MultiChoice.answers + MultiChoice.other_choices) = choices
}


mod outline{
    pub struct SingleAnswerMutlipleChoice {
        question: String,
        answer: String,
        other_choices: vec![String, String, String],
    
    }

    pub struct MultiChoice {
        question: String,
        answers: vec![String],
        other_choices: vec![String],
    }

    struct ShortAnswer {
        question: String
    }

}
