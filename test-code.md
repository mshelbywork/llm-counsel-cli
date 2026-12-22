# Planning

**I need to run a request to an LLM API parse the response and print to std out**
* configure API key .env
    - done
* Learn how to read env variables
    - done
* call model
    -done

* parse output to stdOUT
    -done

## next steps
* CLI

* Customization
    - pick a model
        * add api key (interactive)
            - If file is empty or no api is in .env prompt user to select a model and provide the api key with API key name
            - optional flags for expiration date 
* Rate Limiting
* Token counter
    -probably a flag

How the CLI works, I paste some text in the terminal (I'll need a word count cap). The AI receives the test and creates a practice test. A pretest before, a pretest after (I most likely will need to make a tool call and a system prompt) . I'd like a flag to track token use and a flag for model selection. I also need to build some time of rate limiter. 

