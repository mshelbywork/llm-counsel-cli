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

#### Thought Process
I'm trying to map out the llm-counsel I'm creating. It's a CLI tool. and will potentially be a full-stack website one day. Not for the MVP though. right now I'm mapping the customer journey. 

End user types in the arguments to start the CLI for the first time. if nothing is in .env program launches an interactive setup. Here hey can select form a list of models and providers and add their own API keys. After API keys then it customization options. select counsel members (models), possibly customize prompts. maybe you can add your own prompt  but I won't give away proprietary prompts. I'm thinking of a chat stream flag. where you can stream once info is synthesized. or possibly flags where you can see a potential counsel-members thought process. 

Maybe this has to be a TUI/website? This feels a bit more interactive than I realized. I'll do CLI first as proof of concept. 


/*How the CLI works, I paste some text in the terminal (I'll need a word count cap). The AI receives the test and creates a practice test. A pretest before, a pretest after (I most likely will need to make a tool call and a system prompt) . I'd like a flag to track token use and a flag for model selection. I also need to build some time of rate limiter.*/ 

